//! Alpha Vault `deposit` input decoding; no execution inference or RPC.
//! IDL: https://github.com/MeteoraAg/alpha-vault-sdk/blob/6c45429ffce81529b50530e5c9337039345b2118/idls/alpha_vault.json
use crate::core::events::{DexEvent, EventMetadata, MeteoraAlphaVaultDepositInstructionEvent};
use solana_sdk::pubkey::Pubkey;

pub const DEPOSIT: [u8; 8] = [242, 35, 198, 137, 82, 225, 242, 182];

/// The caller must route using the actual Alpha Vault program ID.
/// Only decode the fixed official layout; unknown methods remain unclassified.
pub fn parse_instruction(
    data: &[u8],
    accounts: &[Pubkey],
    metadata: EventMetadata,
) -> Option<DexEvent> {
    if data.len() != 16 || data[..8] != DEPOSIT || accounts.len() < 10 {
        return None;
    }
    if accounts[9] != super::program_ids::METEORA_ALPHA_VAULT_PROGRAM_ID {
        return None;
    }
    Some(DexEvent::MeteoraAlphaVaultDepositInstruction(
        MeteoraAlphaVaultDepositInstructionEvent {
            metadata,
            vault: accounts[0],
            pool: accounts[1],
            escrow: accounts[2],
            source_token: accounts[3],
            token_vault: accounts[4],
            token_mint: accounts[5],
            token_program: accounts[6],
            owner: accounts[7],
            event_authority: accounts[8],
            program: accounts[9],
            max_amount: u64::from_le_bytes(data[8..16].try_into().ok()?),
        },
    ))
}
