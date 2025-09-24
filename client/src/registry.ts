import * as borsh from 'borsh';

class Assignable {
    constructor(properties: any) {
        for (const [key, value] of Object.entries(properties)) {
            (this as any)[key] = value;
        }
    }
}

export enum MailboxInstruction {
    Initialize = 0,
    SetDefaultIsm = 1,
}

export class CreateMailbox extends Assignable {
    toBuffer() {
        return Buffer.from(borsh.serialize({struct: {instruction: 'u8', local_domain: 'u32'}}, this));
    }
}
