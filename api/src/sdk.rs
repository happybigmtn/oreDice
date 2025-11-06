use steel::*;

use crate::{instruction::*, ID};

pub fn initialize(signer: Pubkey) -> Instruction {
    Instruction::new_with_bytes(ID, Initialize {}.to_bytes().as_slice(), vec![
        AccountMeta::new_readonly(signer, true),
    ])
}

