use arch_program::{account::AccountInfo, entrypoint::{ProgramResult}, msg, program::{next_account_info}, pubkey::Pubkey, system_instruction};
use arch_program::program::invoke;
use arch_program::program_error::ProgramError;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{create_pda_account, SizedData};
use crate::error::ValidatorAnnounceError;
use crate::{announcement_pda_seeds, validator_storage_locations_pda_seeds};
use hyperlane_arch_utils::eth::{announcement_digest, hash_concat, EthAddress, Secp256k1Signature};
use hyperlane_arch_utils::message::Bytes32;
use crate::state::announcement::{Announcement, AnnouncementAccount};
use crate::state::validator_announce::ValidatorAnnounce;
use crate::state::validator_storage_locations::{ValidatorStorageLocations, ValidatorStorageLocationsAccount};

/// Instruction data for the announce instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqAnnounce {
    /// The id of the validator announce.
    pub validator_announce_id: Bytes32,
    /// The address of the validator.
    pub address: EthAddress,
    /// The storage location to announce.
    pub storage_location: String,
    /// The signature of the validator.
    pub signature: Vec<u8>
}

/// Announces a validator.
///
/// Accounts:
/// 0. The validator announce account.
/// 1. The payer and owner account.
/// 2. The announcement account.
/// 3. The validator storage locations account.
/// 4. The system program account.
pub fn announce(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqAnnounce,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: Validator Announce PDA account.
    let validator_announce_info = next_account_info(account_iter)?;
    let validator_announce = ValidatorAnnounce::verify_account_and_fetch_inner(program_id, validator_announce_info)?;

    // Account 1: Payer account.
    let payer_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(ValidatorAnnounceError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(ValidatorAnnounceError::UnauthorizedAccess.into());
    }

    // Account 2: Announcement Replay PDA account.
    let announcement_info = next_account_info(account_iter)?;

    // Account 3: Validator Storage Locations PDA account.
    let validator_storage_locations_info = next_account_info(account_iter)?;

    // Account 4: System Program account.
    let system_program_info = next_account_info(account_iter)?;

    // check if announcement is getting replayed
    let announcement_id = hash_concat(req.address, &req.storage_location);

    let (announcement_key, announcement_bump) =
        Pubkey::find_program_address(announcement_pda_seeds!(validator_announce.validator_announce_id, announcement_id), program_id);

    assert!(announcement_info.key.eq(&announcement_key));

    if !Announcement::verify_account_uninitialized(announcement_info)? {
        return Err(ProgramError::AccountAlreadyInitialized)
    }

    // create announcement replay protection account
    let announcement_account = AnnouncementAccount::from(Announcement {});

    create_pda_account(
        payer_info,
        announcement_account.size(),
        program_id,
        system_program_info,
        announcement_info,
        announcement_pda_seeds!(validator_announce.validator_announce_id, announcement_id, announcement_bump),
    )?;

    announcement_account.store(announcement_info, false)?;

    // verify signature
    let announcement_digest = announcement_digest(&req.storage_location, validator_announce.local_domain, validator_announce.mailbox_id);
    let signature = Secp256k1Signature::from_bytes(req.signature.as_slice()).unwrap();
    let signer = signature.secp256k1_recover_ethereum_address(&announcement_digest).unwrap();

    if !signer.eq(&req.address) {
        return Err(ValidatorAnnounceError::InvalidSigner.into());
    }

    // update or create validator storage locations account
    if ValidatorStorageLocations::verify_account_uninitialized(validator_storage_locations_info)? {
        let (validator_storage_locations_key, validator_storage_locations_bump) =
            Pubkey::find_program_address(validator_storage_locations_pda_seeds!(validator_announce.validator_announce_id, req.address.as_ref()), program_id);

        assert!(validator_storage_locations_info.key.eq(&validator_storage_locations_key));

        let validator_storage_locations_account = ValidatorStorageLocationsAccount::from(ValidatorStorageLocations {
            validator_announce_id: validator_announce.validator_announce_id,
            validator_address: req.address,

            storage_locations: vec![req.storage_location],
            bump: validator_storage_locations_bump,
        });

        create_pda_account(
            payer_info,
            validator_storage_locations_account.size(),
            program_id,
            system_program_info,
            validator_storage_locations_info,
            validator_storage_locations_pda_seeds!(validator_announce.validator_announce_id, req.address.as_ref(), validator_storage_locations_bump),
        )?;

        validator_storage_locations_account.store(validator_storage_locations_info, false)?;
    } else {
        let mut validator_storage_locations = ValidatorStorageLocations::verify_account_and_fetch_inner(program_id, validator_storage_locations_info)?;
        // since a storage account can only hold up to 10MiB of data a denial of service attack is possible
        // if a malicious actor announces storage locations until the storage account is full.
        //
        // This is unlikely however because the malicious actor would need to pay for the 10MiB
        // storage gas and we could simply create a new validator announcement account and start over
        // if that happens.
        validator_storage_locations.storage_locations.push(req.storage_location);

        // TODO: get the real rent excempt amount from validator_storage_locations.size() since minimum_rent() is not accurate, using 20 for now
        let needed_lamports = (validator_storage_locations.size() * 20) as u64 - validator_storage_locations_info.lamports();

        if **payer_info.try_borrow_lamports()? < needed_lamports {
            return Err(ProgramError::InsufficientFunds.into());
        }

        msg!("Sending {} lamports from {:?} to {:?}", needed_lamports, payer_info.key, validator_storage_locations_info.key);

        let result = invoke(
            &system_instruction::transfer(payer_info.key, validator_storage_locations_info.key, needed_lamports),
            &[payer_info.clone(), validator_storage_locations_info.clone(), system_program_info.clone()],
        );
        msg!("Transfer result: {:?}", result);

        ValidatorStorageLocationsAccount::from(validator_storage_locations).store(validator_storage_locations_info, true)?;
    }

    msg!("Validator announced");
    Ok(())
}