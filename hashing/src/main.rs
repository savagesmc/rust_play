use std::collections::HashSet;
use std::hash::{Hash, Hasher};

#[derive(Debug)]
enum MyUnion {
    StructA { id: u32, name: String },
    StructB { id: u32, age: u8 },
}

impl PartialEq for MyUnion {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (MyUnion::StructA { id: a_id, .. }, MyUnion::StructA { id: b_id, .. }) => a_id == b_id,
            (MyUnion::StructB { id: a_id, .. }, MyUnion::StructB { id: b_id, .. }) => a_id == b_id,
            _ => false,
        }
    }
}

impl Eq for MyUnion {}

impl Hash for MyUnion {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            MyUnion::StructA { id, .. } => id.hash(state),
            MyUnion::StructB { id, .. } => id.hash(state),
        }
    }
}

fn main() {
    let mut set = HashSet::new();

    // Add instances to the set
    set.insert(MyUnion::StructA { id: 1, name: String::from("Alice") });
    set.insert(MyUnion::StructB { id: 2, age: 30 });

    // Try to insert a duplicate (should not be added)
    set.insert(MyUnion::StructA { id: 1, name: String::from("Bob") });

    // Print the set
    for item in &set {
        println!("{:?}", item);
    }
}
