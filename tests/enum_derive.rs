use msrpce_ndr::{Ndr, NdrDeserialize, NdrSerialize};

#[derive(Debug, PartialEq, NdrSerialize, NdrDeserialize)]
#[ndr(tag_type = u32)]
enum MyUnion {
    #[ndr(tag = 0)]
    First(u32),
    #[ndr(tag = 1)]
    Second { a: u16, b: String },
    #[ndr(tag = 2)]
    Third,
}

#[test]
fn test_enum_derive_first() {
    let ndr = Ndr::new();
    let val = MyUnion::First(42);
    let bytes = ndr.serialize(&val).unwrap();

    // Tag (4 bytes) + Value (4 bytes) = 8 bytes
    assert_eq!(bytes.len(), 8);

    let decoded: MyUnion = ndr.deserialize(&bytes).unwrap();
    assert_eq!(val, decoded);
}

#[test]
fn test_enum_derive_second() {
    let ndr = Ndr::new();
    let val = MyUnion::Second {
        a: 10,
        b: "hello".to_string(),
    };
    let bytes = ndr.serialize(&val).unwrap();
    let decoded: MyUnion = ndr.deserialize(&bytes).unwrap();
    assert_eq!(val, decoded);
}

#[test]
fn test_enum_derive_third() {
    let ndr = Ndr::new();
    let val = MyUnion::Third;
    let bytes = ndr.serialize(&val).unwrap();

    // Tag (4 bytes) = 4 bytes
    assert_eq!(bytes.len(), 4);

    let decoded: MyUnion = ndr.deserialize(&bytes).unwrap();
    assert_eq!(val, decoded);
}

#[derive(Debug, PartialEq, NdrSerialize, NdrDeserialize)]
#[ndr(tag_type = u8)]
enum SmallTag {
    #[ndr(tag = 10)]
    A(u32),
    #[ndr(tag = 20)]
    B(u32),
}

#[test]
fn test_enum_small_tag() {
    let ndr = Ndr::new();
    let val = SmallTag::A(100);
    let bytes = ndr.serialize(&val).unwrap();

    // Tag (1 byte) + Padding (3 bytes to align u32) + Value (4 bytes) = 8 bytes
    assert_eq!(bytes.len(), 8);
    assert_eq!(bytes[0], 10);

    let decoded: SmallTag = ndr.deserialize(&bytes).unwrap();
    assert_eq!(val, decoded);
}
