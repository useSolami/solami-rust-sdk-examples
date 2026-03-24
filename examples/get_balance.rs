#![allow(deprecated)]
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();

    let client = solami::from_env().build().await?;

    let pubkey = Pubkey::from_str("11111111111111111111111111111111")?;
    let balance = client.get_balance(&pubkey).await?;

    let sol = balance as f64 / 1_000_000_000.0;
    println!("Address: {pubkey}");
    println!("Balance: {sol} SOL ({balance} lamports)");

    Ok(())
}
