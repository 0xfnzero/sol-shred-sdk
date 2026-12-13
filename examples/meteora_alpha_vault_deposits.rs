//! Observe Alpha Vault deposit requests, not confirmed presale deposits.
//! SHREDSTREAM_ENDPOINT=... SHREDSTREAM_X_TOKEN=... cargo run --example meteora_alpha_vault_deposits
use sol_shred_sdk::{DexEvent, EventType, EventTypeFilter, ShredStreamClient, ShredStreamConfig};

fn main() -> anyhow::Result<()> {
    let config = ShredStreamConfig {
        auth_token: std::env::var("SHREDSTREAM_X_TOKEN").ok(),
        ..ShredStreamConfig::jito_grpc(std::env::var("SHREDSTREAM_ENDPOINT")?)
    };
    tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(async {
        let client=ShredStreamClient::new_with_config(config).await?;
        // Supply with_address_lookup_resolver with your local ALT cache if needed.
        client.subscribe_with_filter_callback(
            Some(EventTypeFilter::include_only(vec![EventType::MeteoraAlphaVaultDepositInstruction])),
            |event| {
                if let DexEvent::MeteoraAlphaVaultDepositInstruction(e)=event {
                    println!("deposit request: signature={} vault={} escrow={} owner={} token_mint={} max_amount={}",
                        e.metadata.signature,e.vault,e.escrow,e.owner,e.token_mint,e.max_amount);
                }
            }).await?;
        std::future::pending::<()>().await;
        Ok(())
    })
}
