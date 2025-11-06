use solana_program::{pubkey, pubkey::Pubkey};

// Token precision (example placeholder)
pub const TOKEN_DECIMALS: u8 = 9;

// PDA seed bytes
pub const BOARD: &[u8] = b"board";
pub const CONFIG: &[u8] = b"config";
pub const MINER: &[u8] = b"miner";
pub const ROUND: &[u8] = b"round";
pub const TREASURY: &[u8] = b"treasury";
pub const AUTOMATION: &[u8] = b"automation";
pub const STAKE: &[u8] = b"stake";
pub const SEEKER: &[u8] = b"seeker";

// Example special addresses (placeholders)
pub const MINT_ADDRESS: Pubkey = pubkey!("11111111111111111111111111111111");
pub const TREASURY_ADDRESS: Pubkey = pubkey!("11111111111111111111111111111111");

