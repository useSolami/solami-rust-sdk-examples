#![allow(deprecated)]

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();

    let client = solami::from_env().build().await?;

    let (mut stream, unsubscribe) = client.ws().slot_subscribe().await?;

    println!("Subscribed to slot updates...");

    while let Some(slot_info) = futures_util::StreamExt::next(&mut stream).await {
        println!("Slot: {} | Parent: {} | Root: {}", slot_info.slot, slot_info.parent, slot_info.root);
    }

    unsubscribe().await;
    Ok(())
}
