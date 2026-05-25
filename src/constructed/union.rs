//! NDR Union Types
//!
//! According to the NDR specification, a union is a collection of members
//! from which one member is selected by a discriminating tag (discriminant).

use crate::core::{NdrCursor, NdrDeserialize, NdrSerialize};
use crate::error::NdrResult;

/// Trait for types that can serve as union discriminants.
pub trait UnionDiscriminant: NdrSerialize + NdrDeserialize + Copy + PartialEq + Eq {
    fn discriminant(&self) -> Self;
}

// Implement for common discriminant types
impl UnionDiscriminant for u8 {
    fn discriminant(&self) -> Self {
        *self
    }
}
impl UnionDiscriminant for u16 {
    fn discriminant(&self) -> Self {
        *self
    }
}
impl UnionDiscriminant for u32 {
    fn discriminant(&self) -> Self {
        *self
    }
}
impl UnionDiscriminant for i8 {
    fn discriminant(&self) -> Self {
        *self
    }
}
impl UnionDiscriminant for i16 {
    fn discriminant(&self) -> Self {
        *self
    }
}
impl UnionDiscriminant for i32 {
    fn discriminant(&self) -> Self {
        *self
    }
}
impl UnionDiscriminant for bool {
    fn discriminant(&self) -> Self {
        *self
    }
}
impl UnionDiscriminant for char {
    fn discriminant(&self) -> Self {
        *self
    }
}

/// Core trait for union types.
pub trait NdrUnion: Sized {
    type Discriminant: UnionDiscriminant;

    fn get_discriminant(&self) -> Self::Discriminant;

    /// Serializes the union (discriminant + member)
    fn serialize_union(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        self.get_discriminant().serialize(cursor)?;
        self.serialize_member(cursor)
    }

    fn serialize_member(&self, cursor: &mut NdrCursor) -> NdrResult<()>;

    fn deserialize_with_discriminant(
        cursor: &mut NdrCursor,
        discriminant: Self::Discriminant,
    ) -> NdrResult<Self>;
}

/// Macro to implement NdrSerialize and NdrDeserialize for a union type.
#[macro_export]
macro_rules! impl_ndr_union_serialize {
    ($union_name:ident, $discriminant_type:ty) => {
        impl $crate::core::NdrSerialize for $union_name {
            fn serialize(&self, cursor: &mut $crate::core::NdrCursor) -> $crate::NdrResult<()> {
                <Self as $crate::constructed::union::NdrUnion>::serialize_union(self, cursor)
            }
        }

        impl $crate::core::NdrDeserialize for $union_name {
            fn deserialize(cursor: &mut $crate::core::NdrCursor) -> $crate::NdrResult<Self> {
                let discriminant = <$discriminant_type>::deserialize(cursor)?;
                <Self as $crate::constructed::union::NdrUnion>::deserialize_with_discriminant(
                    cursor,
                    discriminant,
                )
            }
        }
    };
}

/// Macro to implement NdrUnion for a simple enum.
#[macro_export]
macro_rules! impl_ndr_union {
    ($union_name:ident, $discriminant_type:ty, $($variant:ident => $discriminant:expr, $type:ty),* $(,)?) => {
        impl $crate::constructed::union::NdrUnion for $union_name {
            type Discriminant = $discriminant_type;

            fn get_discriminant(&self) -> Self::Discriminant {
                match self {
                    $($union_name::$variant(_) => $discriminant,)*
                }
            }

            fn serialize_member(&self, cursor: &mut $crate::core::NdrCursor) -> $crate::NdrResult<()> {
                match self {
                    $($union_name::$variant(val) => val.serialize(cursor),)*
                }
            }

            fn deserialize_with_discriminant(
                cursor: &mut $crate::core::NdrCursor,
                discriminant: Self::Discriminant,
            ) -> $crate::NdrResult<Self> {
                match discriminant {
                    $(d if d == $discriminant => {
                        let val = <$type>::deserialize(cursor)?;
                        Ok($union_name::$variant(val))
                    })*
                    _ => Err(format!("Unknown union discriminant: {:?}", discriminant).into()),
                }
            }
        }

        $crate::impl_ndr_union_serialize!($union_name, $discriminant_type);
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_cursor(buffer: &mut [u8]) -> NdrCursor<'_> {
        use crate::drep::DataRepresentation;
        NdrCursor::new(buffer, DataRepresentation::windows_default())
    }

    // ========== Simple Union ==========

    #[derive(Debug, PartialEq)]
    enum SimpleUnion {
        IntVal(i32),
        FloatVal(f32),
    }

    impl_ndr_union!(SimpleUnion, u8,
        IntVal => 0, i32,
        FloatVal => 1, f32,
    );

    #[test]
    fn test_simple_union_int_variant() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let original = SimpleUnion::IntVal(42);
        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = SimpleUnion::deserialize(&mut cursor).unwrap();

        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_simple_union_float_variant() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let original = SimpleUnion::FloatVal(std::f32::consts::PI);
        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = SimpleUnion::deserialize(&mut cursor).unwrap();

        match deserialized {
            SimpleUnion::FloatVal(v) => assert!((v - std::f32::consts::PI).abs() < 0.0001),
            _ => panic!("Wrong variant"),
        }
    }

    // ========== Union with Boolean Discriminant ==========

    #[derive(Debug, PartialEq)]
    enum BoolUnion {
        TrueVal(u32),
        FalseVal(String),
    }

    impl NdrUnion for BoolUnion {
        type Discriminant = bool;

        fn get_discriminant(&self) -> Self::Discriminant {
            match self {
                BoolUnion::TrueVal(_) => true,
                BoolUnion::FalseVal(_) => false,
            }
        }

        fn serialize_member(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
            match self {
                BoolUnion::TrueVal(v) => v.serialize(cursor),
                BoolUnion::FalseVal(v) => {
                    crate::constructed::string::serialize_varying_string(cursor, 0, v)
                }
            }
        }

        fn deserialize_with_discriminant(
            cursor: &mut NdrCursor,
            discriminant: Self::Discriminant,
        ) -> NdrResult<Self> {
            if discriminant {
                Ok(BoolUnion::TrueVal(u32::deserialize(cursor)?))
            } else {
                Ok(BoolUnion::FalseVal(
                    crate::constructed::string::deserialize_varying_string(cursor)?,
                ))
            }
        }
    }

    impl_ndr_union_serialize!(BoolUnion, bool);

    #[test]
    fn test_bool_union_true() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let original = BoolUnion::TrueVal(12345);
        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = BoolUnion::deserialize(&mut cursor).unwrap();

        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_bool_union_false() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let original = BoolUnion::FalseVal("Hello World".to_string());
        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = BoolUnion::deserialize(&mut cursor).unwrap();

        assert_eq!(original, deserialized);
    }

    // ========== Non-Encapsulated Union ==========

    #[derive(Debug, PartialEq)]
    struct NonEncapsulatedExample {
        pub tag: u8,
        pub value: SimpleUnion,
    }

    impl NdrSerialize for NonEncapsulatedExample {
        fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
            self.tag.serialize(cursor)?;
            self.value.serialize_member(cursor)
        }
    }

    impl NdrDeserialize for NonEncapsulatedExample {
        fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
            let tag = u8::deserialize(cursor)?;
            let value = SimpleUnion::deserialize_with_discriminant(cursor, tag)?;
            Ok(NonEncapsulatedExample { tag, value })
        }
    }

    #[test]
    fn test_non_encapsulated_union() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let original = NonEncapsulatedExample {
            tag: 0,
            value: SimpleUnion::IntVal(42),
        };
        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = NonEncapsulatedExample::deserialize(&mut cursor).unwrap();

        assert_eq!(original.tag, deserialized.tag);
        assert_eq!(original.value, deserialized.value);
    }
}
