use ractor::{Actor, ActorProcessingErr, ActorRef, RpcReplyPort};
use std::collections::BTreeSet;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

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
        myself: ActorRef<Self::Msg>,
        message: Self::Msg,
        state: &mut Self::State,
    ) -> Result<(), ActorProcessingErr> {
        match message {
            ItemManagerMessage::AddItem(id) => {
                let was_new = state.insert(id);
                if was_new {
                    // Calculate time until next second tick + 20 seconds
                    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
                    let current_millis = now.as_millis();
                    let next_second_millis = ((current_millis / 1000) + 1) * 1000;
                    let delay_until_next_second = Duration::from_millis((next_second_millis - current_millis) as u64);
                    let total_delay = delay_until_next_second + Duration::from_secs(20);
                    
                    // Schedule removal
                    ractor::time::send_after(
                        total_delay,
                        myself.clone().into(),
                        move || ItemManagerMessage::RemoveItem(id),
                    );
                    println!("Added item {} - Scheduled removal in {:.1} seconds", id, total_delay.as_secs_f32());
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

    // Add 100 items with 50ms delay between each
    for i in 1..=100 {
        actor_ref
            .send_message(ItemManagerMessage::AddItem(i))
            .unwrap();
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
    }

    // Get initial count using RPC via macro
    let count: usize = ractor::call!(actor_ref, ItemManagerMessage::GetCount).unwrap();
    println!("Initial count via RPC: {}\n", count);

    // Wait and periodically check count until all items are removed
    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        
        let current_count: usize = ractor::call!(actor_ref, ItemManagerMessage::GetCount).unwrap();
        
        if current_count == 0 {
            println!("All items have been automatically removed!");
            break;
        }
        
        println!("Waiting for automatic removal... Current count: {}", current_count);
        
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
    }

    println!("\nTest completed!");
    Ok(())
}
