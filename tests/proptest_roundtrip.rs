#![allow(non_local_definitions)]
use msrpce_ndr::{
    ByteOrder, CharFormat, DataRepresentation, FloatFormat, Ndr, NdrConformantVaryingArray,
    NdrDeserialize, NdrSerialize, NdrWString, TransferSyntax, UniquePtr,
};
use proptest::prelude::*;
use proptest_derive::Arbitrary;

#[derive(Debug, PartialEq, Arbitrary, NdrSerialize, NdrDeserialize, Clone)]
struct SimpleStruct {
    a: u32,
    b: u16,
    c: u8,
    d: i64,
}

#[derive(Debug, PartialEq, Arbitrary, NdrSerialize, NdrDeserialize, Clone)]
struct NestedStruct {
    s: SimpleStruct,
    v: Vec<u32>,
    #[proptest(regex = "[a-zA-Z0-9 ]*")]
    name: String,
}

#[derive(Debug, PartialEq, Arbitrary, NdrSerialize, NdrDeserialize, Clone)]
struct FloatStruct {
    f1: f32,
    f2: f64,
}

fn any_byte_order() -> impl Strategy<Value = ByteOrder> {
    prop_oneof![Just(ByteOrder::Little), Just(ByteOrder::Big)]
}

fn any_transfer_syntax() -> impl Strategy<Value = TransferSyntax> {
    prop_oneof![Just(TransferSyntax::Ndr32), Just(TransferSyntax::Ndr64)]
}

fn any_drep() -> impl Strategy<Value = DataRepresentation> {
    any_byte_order().prop_map(|bo| DataRepresentation {
        byte_order: bo,
        char_format: CharFormat::Ascii,
        float_format: FloatFormat::Ieee,
    })
}

fn any_unique_ptr<T: Arbitrary + 'static>() -> impl Strategy<Value = UniquePtr<T>> {
    any::<Option<T>>().prop_map(|opt| match opt {
        Some(v) => UniquePtr::some(v),
        None => UniquePtr::none(),
    })
}

fn run_roundtrip<T: NdrSerialize + NdrDeserialize + PartialEq + std::fmt::Debug>(
    val: T,
    drep: DataRepresentation,
    syntax: TransferSyntax,
) {
    if matches!(syntax, TransferSyntax::Ndr64) && !drep.is_ndr64_compatible() {
        return;
    }

    let ndr = Ndr::with_drep_and_syntax(drep, syntax);
    let bytes = match ndr.serialize(&val) {
        Ok(b) => b,
        Err(_) => return,
    };
    let decoded: T = ndr.deserialize(&bytes).expect("Deserialization failed");
    assert_eq!(val, decoded);
}

proptest! {
    #[test]
    fn test_u32_roundtrip(val in any::<u32>(), drep in any_drep(), syntax in any_transfer_syntax()) {
        run_roundtrip(val, drep, syntax);
    }

    #[test]
    fn test_i64_roundtrip(val in any::<i64>(), drep in any_drep(), syntax in any_transfer_syntax()) {
        run_roundtrip(val, drep, syntax);
    }

    #[test]
    fn test_floats_roundtrip(val in any::<FloatStruct>(), drep in any_drep(), syntax in any_transfer_syntax()) {
        run_roundtrip(val, drep, syntax);
    }

    #[test]
    fn test_unique_ptr_roundtrip(val in any_unique_ptr::<u32>(), drep in any_drep(), syntax in any_transfer_syntax()) {
        run_roundtrip(val, drep, syntax);
    }

    #[test]
    fn test_conformant_varying_array_roundtrip(
        elements in prop::collection::vec(any::<u32>(), 0..20),
        drep in any_drep(),
        syntax in any_transfer_syntax()
    ) {
        let array = NdrConformantVaryingArray::new(elements);
        run_roundtrip(array, drep, syntax);
    }

    #[test]
    fn test_nested_struct_roundtrip(val in any::<NestedStruct>(), drep in any_drep(), syntax in any_transfer_syntax()) {
        run_roundtrip(val, drep, syntax);
    }

    #[test]
    fn test_wstring_roundtrip(val in any::<String>(), drep in any_drep(), syntax in any_transfer_syntax()) {
        if !matches!(syntax, TransferSyntax::Ndr64) || drep.is_ndr64_compatible() {
            let ndr = Ndr::with_drep_and_syntax(drep, syntax);
            let wstring = NdrWString::new(val);
            if let Ok(bytes) = ndr.serialize(&wstring) {
                let decoded: NdrWString = ndr.deserialize(&bytes).unwrap();
                assert_eq!(wstring, decoded);
            }
        }
    }

    #[test]
    fn test_no_panic_on_random_bytes(bytes in prop::collection::vec(any::<u8>(), 0..512)) {
        let configs = [
            (DataRepresentation::windows_default(), TransferSyntax::Ndr32),
            (DataRepresentation::windows_default(), TransferSyntax::Ndr64),
            (DataRepresentation { byte_order: ByteOrder::Big, ..DataRepresentation::windows_default() }, TransferSyntax::Ndr32),
        ];

        for (drep, syntax) in configs {
            let ndr = Ndr::with_drep_and_syntax(drep, syntax);
            let _ = ndr.deserialize::<u32>(&bytes);
            let _ = ndr.deserialize::<String>(&bytes);
            let _ = ndr.deserialize::<SimpleStruct>(&bytes);
            let _ = ndr.deserialize::<NdrConformantVaryingArray<u32>>(&bytes);
        }
    }
}
