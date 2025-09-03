use std::collections::{BTreeSet, HashMap};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, SystemTime};

// Encapsulates a time-ordered set of (expiration_time, id) with fast remove by id.
struct ExpirationSet {
    // Ordered by (SystemTime, id) so we can get the next deadline quickly.
    set: BTreeSet<(SystemTime, u64)>,
    // Secondary index to remove by id efficiently: id -> expiration_time
    index: HashMap<u64, SystemTime>,
}

impl ExpirationSet {
    fn new() -> Self {
        Self {
            set: BTreeSet::new(),
            index: HashMap::new(),
        }
    }

    fn insert(&mut self, id: u64, when: SystemTime) {
        // If the id already exists, remove the old one first to avoid duplicates.
        if let Some(old_when) = self.index.remove(&id) {
            self.set.remove(&(old_when, id));
        }
        self.set.insert((when, id));
        self.index.insert(id, when);
    }

    fn remove(&mut self, id: u64) -> bool {
        if let Some(when) = self.index.remove(&id) {
            self.set.remove(&(when, id))
        } else {
            false
        }
    }

    // Returns the soonest expiration time, if any.
    fn next_deadline(&self) -> Option<SystemTime> {
        self.set.iter().next().map(|(t, _)| *t)
    }

    // Take and return all ids that have expired at or before `now`.
    fn take_due(&mut self, now: SystemTime) -> Vec<u64> {
        // Collect due keys first to avoid borrowing issues.
        let due: Vec<(SystemTime, u64)> = self
            .set
            .range(..=(now, u64::MAX))
            .cloned()
            .collect();

        if due.is_empty() {
            return Vec::new();
        }

        let mut ids = Vec::with_capacity(due.len());
        for (when, id) in due {
            let removed_from_set = self.set.remove(&(when, id));
            let removed_from_index = self.index.remove(&id).is_some();
            if removed_from_set && removed_from_index {
                ids.push(id);
            }
        }
        ids
    }

    fn is_empty(&self) -> bool {
        self.set.is_empty()
    }

    fn len(&self) -> usize {
        self.set.len()
    }
}

// Messages to control the expiration thread.
#[derive(Debug)]
enum Command {
    Add { id: u64, when: SystemTime },
    Remove { id: u64 },
    Shutdown,
}

// Events emitted by the expiration thread back to the main thread.
#[derive(Debug)]
enum Event {
    Expired(Vec<u64>),
    // Could add Stats, Warnings, etc.
}

struct ExpirationHandle {
    cmd_tx: mpsc::Sender<Command>,
    event_rx: mpsc::Receiver<Event>,
    join_handle: thread::JoinHandle<()>,
}

impl ExpirationHandle {
    fn new() -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<Command>();
        let (event_tx, event_rx) = mpsc::channel::<Event>();

        let join_handle = thread::spawn(move || {
            let mut set = ExpirationSet::new();

            loop {
                // Expire anything due now before we wait again.
                let now = SystemTime::now();
                let expired = set.take_due(now);
                if !expired.is_empty() {
                    // Best-effort send; exit if receiver is gone.
                    if event_tx.send(Event::Expired(expired)).is_err() {
                        break;
                    }
                    // Continue loop to check for more immediate expirations or recompute timeout.
                    continue;
                }

                // Compute how long to wait for either next event or command.
                let timeout = match set.next_deadline() {
                    Some(deadline) => match deadline.duration_since(now) {
                        Ok(d) => d,
                        // If the clock moved backward or deadline <= now, don't wait.
                        Err(_) => Duration::from_secs(0),
                    },
                    None => {
                        // No items: wait for new commands with a reasonably long timeout
                        // to allow periodic wakeups.
                        Duration::from_secs(1)
                    }
                };

                match cmd_rx.recv_timeout(timeout) {
                    Ok(Command::Add { id, when }) => {
                        set.insert(id, when);
                    }
                    Ok(Command::Remove { id }) => {
                        set.remove(id);
                    }
                    Ok(Command::Shutdown) => {
                        // Drain any due items one last time before exiting
                        let now = SystemTime::now();
                        let expired = set.take_due(now);
                        if !expired.is_empty() {
                            let _ = event_tx.send(Event::Expired(expired));
                        }
                        break;
                    }
                    Err(RecvTimeoutError::Timeout) => {
                        // Timeout means either an item became due or the next deadline is in the future.
                        // Loop back to take_due.
                        continue;
                    }
                    Err(RecvTimeoutError::Disconnected) => {
                        // Command channel closed: exit.
                        break;
                    }
                }
            }
        });

        Self {
            cmd_tx,
            event_rx,
            join_handle,
        }
    }

    fn add(&self, id: u64, when: SystemTime) {
        // Ignore send errors if thread is gone.
        let _ = self.cmd_tx.send(Command::Add { id, when });
    }

    fn remove(&self, id: u64) {
        let _ = self.cmd_tx.send(Command::Remove { id });
    }

    fn shutdown(self) {
        let _ = self.cmd_tx.send(Command::Shutdown);
        let _ = self.join_handle.join();
    }
}

fn main() {
    println!("Starting time-based BTreeSet manager demo...");

    let handle = ExpirationHandle::new();

    let mut item_counter: u64 = 0;
    let mut items_added: u64 = 0;
    let target_items: u64 = 100;
    let mut items_expired: u64 = 0;

    let start = SystemTime::now();
    let mut last_print_second: u64 = 0;

    // Main loop: add items, and process expiration events coming from the thread.
    while items_expired < target_items {
        let now = SystemTime::now();

        // Print status every second (based on elapsed since start for a stable counter)
        let elapsed_secs = match now.duration_since(start) {
            Ok(d) => d.as_secs(),
            Err(_) => 0,
        };
        if elapsed_secs > last_print_second {
            println!(
                "Running... Elapsed: {}s, Items added: {}, Items expired: {}",
                elapsed_secs, items_added, items_expired
            );
            last_print_second = elapsed_secs;
        }

        // Add new items until we reach target
        if items_added < target_items {
            item_counter += 1;
            let expiration_time = now + Duration::from_secs(21);
            handle.add(item_counter, expiration_time);
            items_added += 1;
            println!(
                "Main: queued item {} with expiration at {:?}",
                item_counter, expiration_time
            );
        }

        // Non-blocking drain of events
        while let Ok(event) = handle.event_rx.try_recv() {
            match event {
                Event::Expired(ids) => {
                    for id in ids {
                        items_expired += 1;
                        println!("Main: received expiration for item {}", id);
                    }
                }
            }
        }

        // Simulate some work
        thread::sleep(Duration::from_millis(50));
    }

    println!(
        "All {} items have been added and expired. Exiting...",
        target_items
    );

    // Clean shutdown of the expiration thread
    handle.shutdown();
}
