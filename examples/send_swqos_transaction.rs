#![allow(deprecated)]
use solami::system_instruction;
use solana_sdk::{pubkey::Pubkey, signer::{Signer, keypair::Keypair}, transaction::Transaction};
use std::str::FromStr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();

    let client = solami::from_env().build_with_swqos().await?;
    let payer = Keypair::from_base58_string(&std::env::var("SOLANA_KEYPAIR").unwrap());
    let recipient = Pubkey::from_str("11111111111111111111111111111112")?;
    println!("Payer: {}", payer.pubkey());
    println!("Recipient: {recipient}");
    let blockhash = client.get_latest_blockhash().await?;
    let ix = system_instruction::transfer(
        &payer.pubkey(),
        &recipient,
        1
    );
    let tip_ix = solami::build_tip_ix(&payer.pubkey(), 0.0001);
    let tx = Transaction::new_signed_with_payer(
        &[ix, tip_ix],
        Some(&payer.pubkey()),
        &[&payer],
        blockhash,
    );
    let sig = client.land_transaction(&tx.into()).await?;
    println!("Transaction signature: {sig}");

    Ok(())
}
