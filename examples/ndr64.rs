//! Exemple NDR64 pour un stub MS-RPCE sans PDU/bind/request.
//!
//! Exécuter avec : cargo run --example ndr64

use msrpce_ndr::{
    Ndr, NdrConformantVaryingArray, NdrCursor, NdrDeserialize, NdrResult, NdrSerialize, NdrWString,
    UniquePtr,
};

#[derive(Debug, PartialEq, Clone)]
struct LookupStub {
    server: NdrWString,
    opnums: NdrConformantVaryingArray<u16>,
    optional_flags: UniquePtr<u32>,
}

impl NdrSerialize for LookupStub {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        self.server.serialize(cursor)?;
        self.opnums.serialize(cursor)?;
        self.optional_flags.serialize(cursor)
    }
}

impl NdrDeserialize for LookupStub {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        Ok(Self {
            server: NdrWString::deserialize(cursor)?,
            opnums: NdrConformantVaryingArray::<u16>::deserialize(cursor)?,
            optional_flags: UniquePtr::<u32>::deserialize(cursor)?,
        })
    }
}

fn main() -> Result<(), msrpce_ndr::NdrError> {
    let ndr = Ndr::new_ndr64();
    let stub = LookupStub {
        server: NdrWString::new("SERVER01"),
        opnums: NdrConformantVaryingArray::new(vec![0, 1, 2, 3]),
        optional_flags: UniquePtr::some(0x1122_3344),
    };

    let bytes = ndr.serialize(&stub)?;
    let decoded: LookupStub = ndr.deserialize(&bytes)?;

    assert_eq!(stub, decoded);
    println!("NDR64 stub roundtrip: {} bytes", bytes.len());
    println!("Hex: {:02x?}", bytes);
    Ok(())
}
