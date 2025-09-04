use std::collections::BTreeSet;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub enum BTreeMessage {
    AddItem(u32),
    RemoveItem(u32),
    GetCount,
}

#[derive(Debug, Clone)]
pub enum BTreeResponse {
    Count(usize),
    ExpiredItem(u32),
}

#[derive(Debug)]
pub struct TimeBTreeManager {
    btree_set: BTreeSet<(u64, u32)>,
}

impl TimeBTreeManager {
    pub fn new() -> Self {
        TimeBTreeManager {
            btree_set: BTreeSet::new(),
        }
    }

    pub fn add_item(&mut self, item_id: u32) {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let expiration_time = current_time + 21; // 20 seconds from next 1-second boundary
        self.btree_set.insert((expiration_time, item_id));
    }

    pub fn remove_item(&mut self, item_id: u32) {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let expired_items: Vec<(u64, u32)> = self
            .btree_set
            .range(..(current_time + 1, 0))
            .cloned()
            .collect();

        for expired_item in expired_items {
            if expired_item.1 == item_id {
                self.btree_set.remove(&expired_item);
                break;
            }
        }
    }

    pub fn get_count(&self) -> usize {
        self.btree_set.len()
    }

    pub fn process_expired_items(&mut self) -> Vec<u32> {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let expired_items: Vec<(u64, u32)> = self
            .btree_set
            .range(..(current_time + 1, 0))
            .cloned()
            .collect();

        let mut expired_ids = Vec::new();
        
        for expired_item in expired_items {
            self.btree_set.remove(&expired_item);
            expired_ids.push(expired_item.1);
        }
        
        expired_ids
    }
}

fn main() {
    // Create separate channels for requests and responses
    let (request_tx, request_rx) = mpsc::channel();
    let (response_tx, response_rx) = mpsc::channel();
    
    let mut item_counter = 0u32;
    let mut items_added = 0u32;
    let mut last_print_second = 0u64;

    // Start the BTree manager thread
    thread::spawn(move || {
        let mut manager = TimeBTreeManager::new();
        
        loop {
            // Process messages from the main thread
            let mut messages = Vec::new();
            while let Ok(msg) = request_rx.try_recv() {
                messages.push(msg);
            }

            for msg in messages {
                match msg {
                    BTreeMessage::AddItem(item_id) => {
                        manager.add_item(item_id);
                    }
                    BTreeMessage::RemoveItem(item_id) => {
                        manager.remove_item(item_id);
                    }
                    BTreeMessage::GetCount => {
                        let count = manager.get_count();
                        response_tx.send(BTreeResponse::Count(count)).unwrap();
                    }
                }
            }

            // Check for expired items every 50ms
            let expired_ids = manager.process_expired_items();
            for expired_id in expired_ids {
                response_tx.send(BTreeResponse::ExpiredItem(expired_id)).unwrap();
            }

            // Sleep briefly to avoid busy waiting
            thread::sleep(Duration::from_millis(50));
        }
    });

    println!("Starting time-based BTreeSet demo with threaded manager...");

    while items_added < 100 || {
        // Send a message to get the count and wait for response
        request_tx.send(BTreeMessage::GetCount).unwrap();
        let count_response = response_rx.recv().unwrap();
        if let BTreeResponse::Count(count) = count_response {
            count > 0
        } else {
            false
        }
    } {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // Print status every second
        if current_time > last_print_second {
            request_tx.send(BTreeMessage::GetCount).unwrap();
            let count_response = response_rx.recv().unwrap();
            let count = if let BTreeResponse::Count(c) = count_response { c } else { 0 };
            println!("Running... Current time: {}, Items in set: {}, Items added: {}", 
                current_time, count, items_added);
            last_print_second = current_time;
        }

        // Add new items only if we haven't reached 100 yet
        if items_added < 100 {
            item_counter += 1;
            request_tx.send(BTreeMessage::AddItem(item_counter)).unwrap();
            items_added += 1;
            
            println!("Added item {} at current time {}", 
                item_counter, current_time);
        }

        // Handle responses from the manager
        let mut responses = Vec::new();
        while let Ok(response) = response_rx.try_recv() {
            responses.push(response);
        }

        for response in responses {
            if let BTreeResponse::ExpiredItem(item_id) = response {
                println!("Removed expired item {} at current time {}", 
                    item_id, current_time);
            }
        }

        // Sleep for 50ms
        thread::sleep(Duration::from_millis(50));
    }

    println!("All 100 items have been added and expired. Exiting...");
}