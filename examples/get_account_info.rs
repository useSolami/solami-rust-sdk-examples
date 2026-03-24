#![allow(deprecated)]
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();

    let client = solami::from_env().build().await?;

    let pubkey = Pubkey::from_str("11111111111111111111111111111111")?;
    let account = client.get_account(&pubkey).await?;

    println!("Address: {pubkey}");
    println!("Lamports: {}", account.lamports);
    println!("Owner: {}", account.owner);
    println!("Executable: {}", account.executable);
    println!("Data length: {}", account.data.len());

    Ok(())
}
