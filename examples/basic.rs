//! Exemple basique sans macros derive
//!
//! Exécuter avec : cargo run --example basic

use ndr_rs::{Ndr, NdrCursor, NdrDeserialize, NdrSerialize};

// Implémentation manuelle
struct Person {
    id: u32,
    name: String,
    age: u8,
}

impl NdrSerialize for Person {
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        self.id.serialize(cursor)?;
        self.name.serialize(cursor)?;
        self.age.serialize(cursor)?;
        Ok(())
    }
}

impl NdrDeserialize for Person {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        Ok(Person {
            id: u32::deserialize(cursor)?,
            name: String::deserialize(cursor)?,
            age: u8::deserialize(cursor)?,
        })
    }
}

fn main() -> Result<(), ndr_rs::NdrError> {
    println!("=== NDR Basic Demo ===\n");

    let ndr = Ndr::new();
    let alice = Person {
        id: 42,
        name: "Alice".to_string(),
        age: 30,
    };

    let bytes = ndr.serialize(&alice)?;
    println!("Serialized {} bytes", bytes.len());
    println!("Hex: {:02x?}", bytes);

    let decoded: Person = ndr.deserialize(&bytes)?;
    println!(
        "Decoded: id={}, name={}, age={}",
        decoded.id, decoded.name, decoded.age
    );

    assert_eq!(alice.id, decoded.id);
    assert_eq!(alice.name, decoded.name);
    assert_eq!(alice.age, decoded.age);

    println!("\n✅ All tests passed!");
    Ok(())
}
