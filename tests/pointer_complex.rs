use msrpce_ndr::core::NdrCursor;
use msrpce_ndr::{
    FullPtr, FullPtrContext, Ndr, NdrDeserialize, NdrSerialize, SerializePtrContext, UniquePtr,
};

#[derive(Debug, PartialEq, Clone)]
struct LinkedNode {
    value: u32,
    next: FullPtr<Box<LinkedNode>>,
}

// Manually implementing for LinkedNode because it's recursive and needs FullPtr logic
impl NdrSerialize for LinkedNode {
    fn serialize(&self, cursor: &mut NdrCursor) -> msrpce_ndr::NdrResult<()> {
        self.value.serialize(cursor)?;
        self.next.serialize(cursor)
    }
}

impl NdrDeserialize for LinkedNode {
    fn deserialize(cursor: &mut NdrCursor) -> msrpce_ndr::NdrResult<Self> {
        Ok(LinkedNode {
            value: u32::deserialize(cursor)?,
            next: FullPtr::<Box<LinkedNode>>::deserialize(cursor)?,
        })
    }
}

#[test]
fn test_recursive_linked_list() {
    let list = LinkedNode {
        value: 1,
        next: FullPtr::some(Box::new(LinkedNode {
            value: 2,
            next: FullPtr::none(),
        })),
    };

    let ndr = Ndr::new();
    let bytes = ndr.serialize(&list).unwrap();
    let decoded: LinkedNode = ndr.deserialize(&bytes).unwrap();

    assert_eq!(list, decoded);
}

#[test]
fn test_aliased_pointers() {
    // Dans NDR, l'aliasing est géré via des ReferentIds.
    // Si deux pointeurs pointent vers la même adresse, ils devraient avoir le même ID.

    let mut ctx = SerializePtrContext::new();
    let ndr = Ndr::new();

    let data = 42u32;
    let ptr1 = &data as *const u32 as *const ();
    let ptr2 = &data as *const u32 as *const (); // Alias

    let p1 = FullPtrContext::some(data);

    let mut cursor = NdrCursor::new_writer(*ndr.drep());
    // On sérialise deux fois le même "objet" (via son adresse)
    p1.serialize_with_context(&mut cursor, &mut ctx, ptr1, false)
        .unwrap();
    p1.serialize_with_context(&mut cursor, &mut ctx, ptr2, false)
        .unwrap();

    let bytes = cursor.into_inner();

    // Le premier pointeur devrait être ID(1) + valeur(42)
    // Le second pointeur devrait être juste ID(1)
    assert_eq!(bytes.len(), 4 + 4 + 4);
    assert_eq!(&bytes[0..4], &[1, 0, 0, 0]); // ID 1 (LE)
    assert_eq!(&bytes[4..8], &[42, 0, 0, 0]); // Value 42
    assert_eq!(&bytes[8..12], &[1, 0, 0, 0]); // ID 1 (encore)
}

#[test]
fn test_circular_reference_detection() {
    let mut ctx = SerializePtrContext::new();
    let ndr = Ndr::new();
    let mut cursor = NdrCursor::new_writer(*ndr.drep());

    let val = 100u32;
    let ptr_addr = &val as *const u32 as *const ();
    let p = FullPtrContext::some(val);

    // Première sérialisation : écrit l'ID et la valeur
    p.serialize_with_context(&mut cursor, &mut ctx, ptr_addr, false)
        .unwrap();
    let pos1 = cursor.position();

    // Deuxième sérialisation (le cycle/alias) : ne doit écrire que l'ID
    p.serialize_with_context(&mut cursor, &mut ctx, ptr_addr, false)
        .unwrap();
    let pos2 = cursor.position();

    assert_eq!(pos1, 8); // ID(4) + u32(4)
    assert_eq!(pos2 - pos1, 4); // Juste ID(4)
}

#[test]
fn test_deeply_nested_pointer_deferrals() {
    // Structure: Level1 -> Ptr(Level2) -> Ptr(Level3) -> Ptr(u32)
    #[derive(Debug, PartialEq, Clone)]
    struct Level3 {
        val: u32,
        ptr: UniquePtr<u32>,
    }
    #[derive(Debug, PartialEq, Clone)]
    struct Level2 {
        val: u32,
        ptr: UniquePtr<Level3>,
    }
    #[derive(Debug, PartialEq, Clone)]
    struct Level1 {
        val: u32,
        ptr: UniquePtr<Level2>,
    }

    impl NdrSerialize for Level3 {
        fn serialize(&self, cursor: &mut NdrCursor) -> msrpce_ndr::NdrResult<()> {
            self.val.serialize(cursor)?;
            self.ptr.serialize(cursor)
        }
    }
    impl NdrDeserialize for Level3 {
        fn deserialize(cursor: &mut NdrCursor) -> msrpce_ndr::NdrResult<Self> {
            Ok(Level3 {
                val: u32::deserialize(cursor)?,
                ptr: UniquePtr::deserialize(cursor)?,
            })
        }
    }
    impl NdrSerialize for Level2 {
        fn serialize(&self, cursor: &mut NdrCursor) -> msrpce_ndr::NdrResult<()> {
            self.val.serialize(cursor)?;
            self.ptr.serialize(cursor)
        }
    }
    impl NdrDeserialize for Level2 {
        fn deserialize(cursor: &mut NdrCursor) -> msrpce_ndr::NdrResult<Self> {
            Ok(Level2 {
                val: u32::deserialize(cursor)?,
                ptr: UniquePtr::deserialize(cursor)?,
            })
        }
    }
    impl NdrSerialize for Level1 {
        fn serialize(&self, cursor: &mut NdrCursor) -> msrpce_ndr::NdrResult<()> {
            self.val.serialize(cursor)?;
            self.ptr.serialize(cursor)
        }
    }
    impl NdrDeserialize for Level1 {
        fn deserialize(cursor: &mut NdrCursor) -> msrpce_ndr::NdrResult<Self> {
            Ok(Level1 {
                val: u32::deserialize(cursor)?,
                ptr: UniquePtr::deserialize(cursor)?,
            })
        }
    }

    let data = Level1 {
        val: 1,
        ptr: UniquePtr::some(Level2 {
            val: 2,
            ptr: UniquePtr::some(Level3 {
                val: 3,
                ptr: UniquePtr::some(4),
            }),
        }),
    };

    let ndr = Ndr::new();
    let bytes = ndr.serialize(&data).unwrap();

    // Ordre attendu en NDR :
    // [Header Level1 (val=1, ptr_id=0x020000)]
    // [Referent Level2 (val=2, ptr_id=0x020004)]
    // [Referent Level3 (val=3, ptr_id=0x020008)]
    // [Referent u32 (val=4)]

    assert_eq!(bytes.len(), 4 + 4 + 4 + 4 + 4 + 4 + 4);

    let decoded: Level1 = ndr.deserialize(&bytes).unwrap();
    assert_eq!(data, decoded);
}
