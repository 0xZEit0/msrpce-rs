use msrpce_ndr::{
    Ndr, NdrConformantVaryingArray, NdrCursor, NdrDeserialize, NdrResult, NdrSerialize, NdrWString,
    UniquePtr,
};

#[derive(Debug, Clone, PartialEq)]
struct Stub {
    object_id: u32,
    name: NdrWString,
    opnums: NdrConformantVaryingArray<u16>,
    flags: UniquePtr<u32>,
}

impl NdrSerialize for Stub {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        self.object_id.serialize(cursor)?;
        self.name.serialize(cursor)?;
        self.opnums.serialize(cursor)?;
        self.flags.serialize(cursor)
    }
}

impl NdrDeserialize for Stub {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        Ok(Self {
            object_id: u32::deserialize(cursor)?,
            name: NdrWString::deserialize(cursor)?,
            opnums: NdrConformantVaryingArray::<u16>::deserialize(cursor)?,
            flags: UniquePtr::<u32>::deserialize(cursor)?,
        })
    }
}

#[test]
fn high_level_round_trips_stub_ndr32() {
    let stub = Stub {
        object_id: 0x1122_3344,
        name: NdrWString::new("SERVER01"),
        opnums: NdrConformantVaryingArray::new(vec![0, 1, 2, 3]),
        flags: UniquePtr::some(0xAABB_CCDD),
    };

    let ndr = Ndr::new();
    let bytes = ndr.serialize(&stub).unwrap();
    let decoded = ndr.deserialize::<Stub>(&bytes).unwrap();

    assert_eq!(decoded, stub);
}

#[test]
fn high_level_round_trips_stub_ndr64() {
    let stub = Stub {
        object_id: 0x1122_3344,
        name: NdrWString::new("SERVER01"),
        opnums: NdrConformantVaryingArray::new(vec![0, 1, 2, 3]),
        flags: UniquePtr::some(0xAABB_CCDD),
    };

    let ndr = Ndr::new_ndr64();
    let bytes = ndr.serialize(&stub).unwrap();
    let decoded = ndr.deserialize::<Stub>(&bytes).unwrap();

    assert_eq!(decoded, stub);
}
