use ractor::{Actor, ActorProcessingErr, ActorRef, RpcReplyPort};
use std::collections::BTreeSet;

#[derive(Debug)]
pub enum ItemManagerMessage {
    AddItem(u32),
    RemoveItem(u32),
    GetCount(RpcReplyPort<usize>),
}

pub struct ItemManager;

impl ItemManager {
    pub fn new() -> Self {
        Self
    }
}

#[ractor::async_trait]
impl Actor for ItemManager {
    type Msg = ItemManagerMessage;
    type State = BTreeSet<u32>;
    type Arguments = ();

    async fn pre_start(
        &self,
        _myself: ActorRef<Self::Msg>,
        _args: Self::Arguments,
    ) -> Result<Self::State, ActorProcessingErr> {
        println!("ItemManager actor started");
        Ok(BTreeSet::new())
    }

    async fn handle(
        &self,
        _myself: ActorRef<Self::Msg>,
        message: Self::Msg,
        state: &mut Self::State,
    ) -> Result<(), ActorProcessingErr> {
        match message {
            ItemManagerMessage::AddItem(id) => {
                let was_new = state.insert(id);
                if was_new {
                    println!("Added item: {}", id);
                } else {
                    println!("Item already exists: {}", id);
                }
            }
            ItemManagerMessage::RemoveItem(id) => {
                let was_present = state.remove(&id);
                if was_present {
                    println!("Removed item: {}", id);
                } else {
                    println!("Item not found: {}", id);
                }
            }
            ItemManagerMessage::GetCount(reply) => {
                let count = state.len();
                println!("Current item count: {}", count);
                if let Err(e) = reply.send(count) {
                    eprintln!("Failed to send reply: {:?}", e);
                }
            }
        }
        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let item_manager = ItemManager::new();
    let (actor_ref, _handle) = Actor::spawn(None, item_manager, ()).await?;

    println!("Starting ItemManager test...\n");

    // Add some items
    actor_ref
        .send_message(ItemManagerMessage::AddItem(1))
        .unwrap();

    actor_ref
        .send_message(ItemManagerMessage::AddItem(2))
        .unwrap();

    actor_ref
        .send_message(ItemManagerMessage::AddItem(3))
        .unwrap();

    // Try to add a duplicate
    actor_ref
        .send_message(ItemManagerMessage::AddItem(1))
        .unwrap();

    // Get count using RPC via macro
    let count: usize = ractor::call!(actor_ref, ItemManagerMessage::GetCount).unwrap();
    println!("Retrieved count via RPC: {}\n", count);

    // Remove an item
    actor_ref
        .send_message(ItemManagerMessage::RemoveItem(2))
        .unwrap();

    // Try to remove a non-existent item
    actor_ref
        .send_message(ItemManagerMessage::RemoveItem(4))
        .unwrap();

    // Get final count
    let final_count: usize = ractor::call!(actor_ref, ItemManagerMessage::GetCount).unwrap();
    println!("Final count via RPC: {}", final_count);

    // Give some time for all messages to be processed
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    println!("\nTest completed!");
    Ok(())
}
