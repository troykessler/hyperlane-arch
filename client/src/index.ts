import { RpcConnection, PubkeyUtil } from '@saturnbtcio/arch-sdk';

async function readAccount() {
  const connection = new RpcConnection('http://localhost:9002');

  const pubkeyFromHex = PubkeyUtil.fromHex('6a2c5ce62a39b75fe03e8b59c7ce041538f8e18426c7f58f114662656881c7eb');

  try {
    const accountInfo = await connection.readAccountInfo(pubkeyFromHex);
    console.log('Account Info:', accountInfo);

    // Get account address
    const address = await connection.getAccountAddress(pubkeyFromHex);
    console.log('Account Address:', address);
  } catch (error) {
    console.error('Error reading account:', error);
  }
}

readAccount()
