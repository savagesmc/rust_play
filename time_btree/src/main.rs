use std::collections::BTreeSet;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn main() {
    let mut btree_set: BTreeSet<(u64, u32)> = BTreeSet::new();
    let mut item_counter = 0u32;
    let mut items_added = 0u32;
    let mut last_print_second = 0u64;

    println!("Starting time-based BTreeSet demo...");

    while items_added < 100 || !btree_set.is_empty() {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // Print status every second
        if current_time > last_print_second {
            println!("Running... Current time: {}, Items in set: {}, Items added: {}", 
                current_time, btree_set.len(), items_added);
            last_print_second = current_time;
        }

        // Add new items only if we haven't reached 100 yet
        if items_added < 100 {
            item_counter += 1;
            let expiration_time = current_time + 21; // 20 seconds from next 1-second boundary
            btree_set.insert((expiration_time, item_counter));
            items_added += 1;
            
            println!("Added item {} with expiration time {} at current time {}", 
                item_counter, expiration_time, current_time);
        }

        // Sleep for 50ms
        thread::sleep(Duration::from_millis(50));

        // Remove expired items
        let expired_items: Vec<(u64, u32)> = btree_set
            .range(..(current_time + 1, 0))
            .cloned()
            .collect();

        for expired_item in expired_items {
            btree_set.remove(&expired_item);
            println!("Removed expired item {} at current time {} (was set to expire at {})", 
                expired_item.1, current_time, expired_item.0);
        }
    }

    println!("All 100 items have been added and expired. Exiting...");
}
