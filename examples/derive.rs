//! Exemple d'utilisation des macros derive pour NDR
//!
//! Exécuter avec : cargo run --example derive --features derive

use msrpce_ndr::{
    Ndr, NdrConformantVaryingArray, NdrCursor, NdrDeserialize, NdrResult, NdrSerialize,
};

/// Une personne avec des champs simples
#[derive(Debug, PartialEq, Clone, NdrSerialize, NdrDeserialize)]
struct Person {
    id: u32,
    name: String,
    age: u8,
    active: bool,
}

/// Une adresse
#[derive(Debug, PartialEq, Clone, NdrSerialize, NdrDeserialize)]
struct Address {
    street: String,
    city: String,
    zip: u32,
}

/// Un employé avec adresse imbriquée
#[derive(Debug, PartialEq, Clone, NdrSerialize, NdrDeserialize)]
struct Employee {
    person: Person,
    address: Address,
    salary: u32,
}

/// Tuple struct (champs anonymes)
#[derive(Debug, PartialEq, Clone, NdrSerialize, NdrDeserialize)]
struct Point(u32, u32, String);

/// Unit struct
#[derive(Debug, PartialEq, Clone, NdrSerialize, NdrDeserialize)]
struct Empty;

/// Enum (version simple - pour l'instant en erreur volontaire)
#[derive(Debug, PartialEq, Clone)]
enum Status {
    Active,
    Inactive,
    Pending(u32),
}

// Implémentation manuelle pour l'enum (car derive ne supporte pas encore les enums)
impl NdrSerialize for Status {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        match self {
            Status::Active => {
                0u8.serialize(cursor)?;
            }
            Status::Inactive => {
                1u8.serialize(cursor)?;
            }
            Status::Pending(code) => {
                2u8.serialize(cursor)?;
                code.serialize(cursor)?;
            }
        }
        Ok(())
    }
}

impl NdrDeserialize for Status {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        let tag = u8::deserialize(cursor)?;
        match tag {
            0 => Ok(Status::Active),
            1 => Ok(Status::Inactive),
            2 => Ok(Status::Pending(u32::deserialize(cursor)?)),
            _ => Err(format!("Invalid status tag: {}", tag).into()),
        }
    }
}

/// Structure avec enum
#[derive(Debug, PartialEq, Clone, NdrSerialize, NdrDeserialize)]
struct User {
    id: u32,
    name: String,
    status: Status, // Utilise l'implémentation manuelle
}

fn main() -> Result<(), msrpce_ndr::NdrError> {
    println!("=== NDR Derive Demo ===\n");

    // 1. Test avec Person
    println!("1. Testing Person struct (auto-derive)");
    let alice = Person {
        id: 42,
        name: "Alice".to_string(),
        age: 30,
        active: true,
    };

    let ndr = Ndr::new();
    let bytes = ndr.serialize(&alice)?;
    println!("   Person: {} bytes", bytes.len());

    let decoded: Person = ndr.deserialize(&bytes)?;
    assert_eq!(alice, decoded);
    println!("   ✅ Person roundtrip successful!\n");

    // 2. Test avec Address imbriquée
    println!("2. Testing Employee struct (nested derive)");
    let bob = Employee {
        person: Person {
            id: 1,
            name: "Bob".to_string(),
            age: 35,
            active: true,
        },
        address: Address {
            street: "123 Main St".to_string(),
            city: "Boston".to_string(),
            zip: 2100,
        },
        salary: 75000,
    };

    let bytes = ndr.serialize(&bob)?;
    println!("   Employee: {} bytes", bytes.len());

    let decoded: Employee = ndr.deserialize(&bytes)?;
    assert_eq!(bob, decoded);
    println!("   ✅ Employee roundtrip successful!\n");

    // 3. Test avec tuple struct
    println!("3. Testing Tuple struct (auto-derive)");
    let point = Point(10, 20, "origin".to_string());

    let bytes = ndr.serialize(&point)?;
    println!("   Point: {} bytes", bytes.len());

    let decoded: Point = ndr.deserialize(&bytes)?;
    assert_eq!(point, decoded);
    println!("   ✅ Point roundtrip successful!\n");

    // 4. Test avec unit struct
    println!("4. Testing Unit struct (auto-derive)");
    let empty = Empty;

    let bytes = ndr.serialize(&empty)?;
    println!("   Empty: {} bytes", bytes.len());

    let decoded: Empty = ndr.deserialize(&bytes)?;
    assert_eq!(empty, decoded);
    println!("   ✅ Empty struct roundtrip successful!\n");

    // 5. Test avec enum (manuel)
    println!("5. Testing Enum (manual implementation)");
    let user = User {
        id: 100,
        name: "Charlie".to_string(),
        status: Status::Pending(42),
    };

    let bytes = ndr.serialize(&user)?;
    println!("   User with Pending: {} bytes", bytes.len());

    let decoded: User = ndr.deserialize(&bytes)?;
    assert_eq!(user, decoded);
    println!("   ✅ User with enum roundtrip successful!\n");

    // 6. Test avec Vec
    println!("6. Testing Vec of Persons");
    let persons = vec![
        Person {
            id: 1,
            name: "A".to_string(),
            age: 20,
            active: true,
        },
        Person {
            id: 2,
            name: "B".to_string(),
            age: 25,
            active: false,
        },
        Person {
            id: 3,
            name: "C".to_string(),
            age: 30,
            active: true,
        },
    ];

    let persons_array = NdrConformantVaryingArray::new(persons.clone());
    let bytes = ndr.serialize(&persons_array)?;
    println!(
        "   NdrConformantVaryingArray<Person>: {} bytes",
        bytes.len()
    );

    let decoded: NdrConformantVaryingArray<Person> = ndr.deserialize(&bytes)?;
    assert_eq!(persons, decoded.elements);
    println!("   ✅ Vec roundtrip successful!\n");

    // 7. Test avec différentes configurations DREP
    println!("7. Testing different DREP configurations");
    use msrpce_ndr::{ByteOrder, CharFormat, DataRepresentation, FloatFormat};

    let person = Person {
        id: 42,
        name: "Test".to_string(),
        age: 30,
        active: true,
    };

    // Little-endian (Windows)
    let ndr_le = Ndr::new();
    let bytes_le = ndr_le.serialize(&person)?;

    // Big-endian
    let drep_be = DataRepresentation {
        byte_order: ByteOrder::Big,
        char_format: CharFormat::Ascii,
        float_format: FloatFormat::Ieee,
    };
    let ndr_be = Ndr::with_drep(drep_be);
    let bytes_be = ndr_be.serialize(&person)?;

    println!("   Little-endian: {} bytes", bytes_le.len());
    println!("   Big-endian: {} bytes", bytes_be.len());
    println!("   Bytes differ? {}", bytes_le != bytes_be);

    // Désérialiser big-endian avec le bon contexte
    let decoded_be: Person = ndr_be.deserialize(&bytes_be)?;
    assert_eq!(person, decoded_be);
    println!("   ✅ Big-endian roundtrip successful!\n");

    println!("=== All tests passed! ===");
    Ok(())
}
