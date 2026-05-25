use msrpce_ndr::{
    drep::DataRepresentation, Ndr, NdrConformantArray, NdrConformantVaryingArray, NdrCursor,
    NdrDeserialize, NdrError,
};

#[test]
fn ndr32_conformant_varying_array_has_expected_wire_format() {
    let value = NdrConformantVaryingArray::new(vec![0x1234u16, 0x5678u16]);

    let bytes = Ndr::new().serialize(&value).unwrap();

    assert_eq!(
        bytes,
        vec![
            2, 0, 0, 0, // max_count
            0, 0, 0, 0, // offset
            2, 0, 0, 0, // actual_count
            0x34, 0x12, // first element
            0x78, 0x56, // second element
        ]
    );
}

#[test]
fn ndr64_conformant_varying_array_uses_64_bit_counts() {
    let value = NdrConformantVaryingArray::new(vec![0x1234u16, 0x5678u16]);

    let bytes = Ndr::new_ndr64().serialize(&value).unwrap();

    assert_eq!(
        bytes,
        vec![
            2, 0, 0, 0, 0, 0, 0, 0, // max_count
            0, 0, 0, 0, 0, 0, 0, 0, // offset
            2, 0, 0, 0, 0, 0, 0, 0, // actual_count
            0x34, 0x12, // first element
            0x78, 0x56, // second element
        ]
    );
}

#[test]
fn bounded_counts_reject_malformed_conformant_array_before_allocation() {
    let bytes = [1, 0, 0x10, 0]; // 1_048_577, one above DEFAULT_MAX_COLLECTION_COUNT.
    let mut cursor = NdrCursor::from_bytes(&bytes, DataRepresentation::windows_default());

    let err = NdrConformantArray::<u8>::deserialize(&mut cursor).unwrap_err();

    assert_eq!(
        err,
        NdrError::InvalidCount {
            value: 1_048_577,
            max: 1_048_576,
        }
    );
}

#[test]
fn high_level_api_rejects_trailing_stub_bytes() {
    let err = Ndr::new()
        .deserialize::<u32>(&[0x78, 0x56, 0x34, 0x12, 0xAA])
        .unwrap_err();

    assert!(err.to_string().contains("remaining after deserialization"));
}
