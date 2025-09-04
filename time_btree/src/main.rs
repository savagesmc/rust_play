use std::collections::{BTreeSet, HashMap};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// Commands sent from main to the timer thread
#[derive(Debug)]
enum Command {
    Add { id: u32, expires_at: u64 },
    Remove(u32),
    Stop,
}

// Events sent from timer thread back to main
#[derive(Debug)]
enum Event {
    Expired(u32),
}

struct Timer {
    cmd_sender: Sender<Command>,
    event_receiver: Receiver<Event>,
}

impl Timer {
    fn new() -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (event_tx, event_rx) = mpsc::channel();

        thread::spawn(move || {
            // Internal state
            let mut set: BTreeSet<(u64, u32)> = BTreeSet::new();
            let mut id_map: HashMap<u32, u64> = HashMap::new();

            loop {
                // Current time for expiration check
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs();

                // Expire items that are due
                let expired: Vec<(u64, u32)> = set
                    .range(..=(now, u32::MAX))
                    .cloned()
                    .collect();
                for (exp, id) in &expired {
                    set.remove(&(*exp, *id));
                    id_map.remove(id);
                    let _ = event_tx.send(Event::Expired(*id));
                }

                // Determine next timeout based on earliest expiration
                let timeout = if let Some((&(next_exp, _))) = set.iter().next() {
                    let dur = if next_exp > now { next_exp - now } else { 0 };
                    Duration::from_secs(dur)
                } else {
                    // No items – wait a long time until a command arrives
                    Duration::from_secs(u64::MAX / 2)
                };

                match cmd_rx.recv_timeout(timeout) {
                    Ok(cmd) => match cmd {
                        Command::Add { id, expires_at } => {
                            set.insert((expires_at, id));
                            id_map.insert(id, expires_at);
                        }
                        Command::Remove(id) => {
                            if let Some(&exp) = id_map.get(&id) {
                                set.remove(&(exp, id));
                                id_map.remove(&id);
                            }
                        }
                        Command::Stop => break,
                    },
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(_) => break,
                }
            }
        });

        Timer { cmd_sender: cmd_tx, event_receiver: event_rx }
    }

    fn add(&self, id: u32, expires_at: u64) {
        let _ = self.cmd_sender.send(Command::Add { id, expires_at });
    }

    fn remove(&self, id: u32) {
        let _ = self.cmd_sender.send(Command::Remove(id));
    }

    fn stop(&self) {
        let _ = self.cmd_sender.send(Command::Stop);
    }

    /// Non‑blocking poll for any expiration events.
    fn poll_events(&self) -> Vec<Event> {
        let mut evs = Vec::new();
        while let Ok(e) = self.event_receiver.try_recv() {
            evs.push(e);
        }
        evs
    }
}

fn main() {
    let timer = Timer::new();
    let mut item_counter: u32 = 0;
    let mut items_added = 0u32;
    let mut last_print_second: u64 = 0;

    println!("Starting time-based BTreeSet demo with thread...");

    let mut expired_count = 0u32;
    while items_added < 100 || expired_count < 100 {
        // Print status every second
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        if current_time > last_print_second {
            println!("Running... Current time: {}", current_time);
            last_print_second = current_time;
        }

        // Add new items only if we haven't reached 100 yet
        if items_added < 100 {
            item_counter += 1;
            let expiration_time = current_time + 21; // 20 seconds from next 1-second boundary
            timer.add(item_counter, expiration_time);
            items_added += 1;
            println!("Added item {} with expiration time {} at current time {}", item_counter, expiration_time, current_time);
        }

        // Sleep a bit to avoid busy loop
        thread::sleep(Duration::from_millis(50));

        // Handle any expired events
        while let Ok(event) = timer.event_receiver.try_recv() {
            match event {
                Event::Expired(id) => {
                    println!("Event: item {} expired", id);
                    expired_count += 1;
                }
            }
        }
    }

    timer.stop();
    println!("All 100 items have been added and expired. Exiting...");
}
