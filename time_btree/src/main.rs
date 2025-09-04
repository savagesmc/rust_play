use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::sync::mpsc;

struct BTreeManager {
    btree_set: Mutex<BTreeSet<(SystemTime, u32)>>,
}

impl BTreeManager {
    pub fn new() -> Self {
        BTreeManager {
            btree_set: Mutex::new(BTreeSet::new()),
        }
    }

    pub fn insert(&self, expiration_time: SystemTime, id: u32) {
        let mut set = self.btree_set.lock().unwrap();
        set.insert((expiration_time, id));
    }

    pub fn remove_old_items(&self, cut_off_time: SystemTime) -> Vec<(SystemTime, u32)> {
        let mut set = self.btree_set.lock().unwrap();
        let expiring_items: Vec<_> = set.range(..cut_off_time)
            .map(|&x| x).collect();

        for item in &expiring_items {
            set.remove(item);
        }

        expiring_items
    }
}

fn main() {

    // Channel to receive input from the main thread
    let (tx, rx) = mpsc::channel();
    let btree_manager = Arc::new(BTreeManager::new());

    // Spawn a new thread for maintenance
    let btree_thread = { // This closure creates and returns
        let btree_manager = Arc::clone(&btree_manager);

        thread::spawn(move || {
            loop {

                // Select either from receiving message or timer ticks
                match rx.recv_timeout(Duration::new(1,0)) {
                    Ok(message) => {
                        btree_manager.insert(message.expiration_time, message.id);
                    },
                     Err(_) =>{
                        println!("No messages received.");
                    }
                }

            }// End of loop

        })// End thread
    };//End spawn

    let mut item_counter = 0u32;
    let mut last_print_second: u64 = 0;

    while item_counter < 1000 {
        //Current time and adding the next item's expiration.
        let current_time = SystemTime::now();
        let next_item_count = Duration::from_secs(2) +  current_time;  // Expiring in 2 seconds

        // Sending items to main worker thread
        tx.send((next_item_count, item_counter)).expect("Could not send message");

        item_counter += 1;

    };// End of while loop.

    btree_thread.join().unwrap();

}

fn main() {
    let btree_manager = Arc::new(BTreeManager::new());
}
