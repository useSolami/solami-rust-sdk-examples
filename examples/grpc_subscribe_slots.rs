#![allow(deprecated)]
use futures_util::StreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();

    let mut client = solami::from_env().build().await?;

    let request = solami::SubscriptionBuilder::new()
        .slots("slot_sub", solami::SubscribeRequestFilterSlots {
            filter_by_commitment: None,
            interslot_updates: Some(false),
        })
        .build();

    let (_sink, mut stream) = client.grpc().subscribe(request).await?;

    println!("Subscribed to slot updates via gRPC...");

    while let Some(Ok(msg)) = stream.next().await {
        if let Some(solami::GrpcUpdateKind::Slot(slot)) = msg.update_oneof {
            println!("Slot: {} | Parent: {:?} | Status: {:?}", slot.slot, slot.parent, slot.status);
        }
    }

    Ok(())
}
