use sqlx::{
    Decode, Encode, Postgres, Type,
    encode::IsNull,
    error::BoxDynError,
    postgres::{PgArgumentBuffer, PgHasArrayType, PgTypeInfo, PgValueRef},
};

use crate::{U15, U31, U63, error::TryFromIntError};

macro_rules! impl_sqlx_numbers {
    ($($type:ident => $inner_signed:ident),*) => {
        $(
            impl Type<Postgres> for $type {
                fn type_info() -> PgTypeInfo {
                    <$inner_signed as Type<Postgres>>::type_info()
                }

                fn compatible(ty: &PgTypeInfo) -> bool {
                    <$inner_signed as Type<Postgres>>::compatible(ty)
                }
            }

            impl PgHasArrayType for $type {
                fn array_type_info() -> PgTypeInfo {
                    <$inner_signed as PgHasArrayType>::array_type_info()
                }

                fn array_compatible(ty: &PgTypeInfo) -> bool {
                    <$inner_signed as PgHasArrayType>::array_compatible(ty)
                }
            }

            impl Encode<'_, Postgres> for $type {
                fn encode_by_ref(&self, buf: &mut PgArgumentBuffer) -> Result<IsNull, BoxDynError> {
                    <$inner_signed as Encode<'_, Postgres>>::encode_by_ref(&self.get_signed(), buf)
                }

                fn size_hint(&self) -> usize {
                    <$inner_signed as Encode<'_, Postgres>>::size_hint(&self.get_signed())
                }
            }

            impl<'r> Decode<'r, Postgres> for $type {
                fn decode(value: PgValueRef<'r>) -> Result<Self, BoxDynError> {
                    let value = <$inner_signed as Decode<'r, Postgres>>::decode(value)?;
                    Self::new_signed(value).ok_or_else(|| TryFromIntError.into())
                }
            }
        )*
    }
}

impl_sqlx_numbers! {
    U15 => i16,
    U31 => i32,
    U63 => i64
}

#[cfg(test)]
mod tests {
    use sqlx::{
        Encode, Postgres, Type, TypeInfo,
        encode::IsNull,
        postgres::{PgArgumentBuffer, PgHasArrayType},
    };

    use crate::{U15, U31, U63};

    macro_rules! sqlx_type_tests {
        ($($type:ident, $inner_signed:ident, $type_name:literal, $test_name:ident),*) => {
            $(
                #[test]
                fn $test_name() {
                    assert_eq!($type_name, <$type as Type<Postgres>>::type_info().name());
                    assert_eq!(
                        concat!($type_name, "[]"),
                        <$type as PgHasArrayType>::array_type_info().name()
                    );

                    for ty in [
                        <i16 as Type<Postgres>>::type_info(),
                        <i32 as Type<Postgres>>::type_info(),
                        <i64 as Type<Postgres>>::type_info(),
                    ] {
                        assert_eq!(
                            ty.name() == $type_name,
                            <$type as Type<Postgres>>::compatible(&ty),
                        );
                    }

                    for value in [$type::MIN, $type::new(1).unwrap(), $type::MAX] {
                        let mut buf = PgArgumentBuffer::default();
                        let mut signed_buf = PgArgumentBuffer::default();
                        let is_null = <$type as Encode<'_, Postgres>>::encode_by_ref(&value, &mut buf).unwrap();
                        let signed_is_null = <$inner_signed as Encode<'_, Postgres>>::encode_by_ref(&value.get_signed(), &mut signed_buf).unwrap();
                        assert!(matches!(is_null, IsNull::No));
                        assert!(matches!(signed_is_null, IsNull::No));
                        assert_eq!(*signed_buf, *buf);
                    }
                }
            )*
        }
    }

    sqlx_type_tests! {
        U15, i16, "INT2", sqlx_type_u15,
        U31, i32, "INT4", sqlx_type_u31,
        U63, i64, "INT8", sqlx_type_u63
    }
}
