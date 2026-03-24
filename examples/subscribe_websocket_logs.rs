#![allow(deprecated)]
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();

    let client = solami::from_env().build().await?;

    let program_id = Pubkey::from_str("11111111111111111111111111111111")?;
    let filter = solana_rpc_client_api::config::RpcTransactionLogsFilter::Mentions(vec![program_id.to_string()]);
    let config = solana_rpc_client_api::config::RpcTransactionLogsConfig {
        commitment: None,
    };

    let (mut stream, unsubscribe) = client.ws().logs_subscribe(filter, config).await?;

    println!("Subscribed to logs for {program_id}...");

    while let Some(log) = futures_util::StreamExt::next(&mut stream).await {
        println!("Signature: {}", log.value.signature);
        for line in &log.value.logs {
            println!("  {line}");
        }
    }

    unsubscribe().await;
    Ok(())
}
