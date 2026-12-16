//! Round-trips against a real Postgres.
//!
//! Run with `DATABASE_URL=postgres://... cargo test --all-features -- --ignored`.

use diesel::{
    ExpressionMethods, IntoSql,
    sql_types::{Array, BigInt, Integer, Nullable, SmallInt},
};
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use naphta::{U15, U31, U63, error::TryFromIntError};

async fn connect() -> AsyncPgConnection {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    AsyncPgConnection::establish(&url).await.unwrap()
}

macro_rules! diesel_postgres_tests {
    ($($type:ident, $inner_signed:ident, $sql_type:ident, $pg_type:literal, $other_pg_type:literal, $test_mod:ident),*) => {
        $(
            mod $test_mod {
                use super::*;

                #[tokio::test]
                #[ignore = "requires DATABASE_URL"]
                async fn round_trip() {
                    let mut conn = connect().await;
                    for value in [$type::MIN, $type::new(1).unwrap(), $type::MAX] {
                        let decoded: $type = diesel::select(value.into_sql::<$sql_type>())
                            .get_result(&mut conn)
                            .await
                            .unwrap();
                        assert_eq!(value, decoded);
                    }
                }

                #[tokio::test]
                #[ignore = "requires DATABASE_URL"]
                async fn stored_as_signed() {
                    let mut conn = connect().await;
                    let equal: bool =
                        diesel::select($type::MAX.into_sql::<$sql_type>().eq($inner_signed::MAX))
                            .get_result(&mut conn)
                            .await
                            .unwrap();
                    assert!(equal);

                    let decoded: $type = diesel::select($inner_signed::MAX.into_sql::<$sql_type>())
                        .get_result(&mut conn)
                        .await
                        .unwrap();
                    assert_eq!($type::MAX, decoded);
                }

                #[tokio::test]
                #[ignore = "requires DATABASE_URL"]
                async fn null() {
                    let mut conn = connect().await;
                    let decoded: Option<$type> =
                        diesel::select(None::<$type>.into_sql::<Nullable<$sql_type>>())
                            .get_result(&mut conn)
                            .await
                            .unwrap();
                    assert_eq!(None, decoded);

                    let decoded: Option<$type> = diesel::select(diesel::dsl::sql::<
                        Nullable<$sql_type>,
                    >(concat!("NULL::", $pg_type)))
                    .get_result(&mut conn)
                    .await
                    .unwrap();
                    assert_eq!(None, decoded);
                }

                #[tokio::test]
                #[ignore = "requires DATABASE_URL"]
                async fn array() {
                    let mut conn = connect().await;
                    let values = vec![$type::MIN, $type::MAX];
                    let decoded: Vec<$type> =
                        diesel::select((&values).into_sql::<Array<$sql_type>>())
                            .get_result(&mut conn)
                            .await
                            .unwrap();
                    assert_eq!(values, decoded);

                    let result = diesel::select(diesel::dsl::sql::<Array<$sql_type>>(concat!(
                        "ARRAY[0, -1]::",
                        $pg_type,
                        "[]"
                    )))
                    .get_result::<Vec<$type>>(&mut conn)
                    .await;
                    assert!(result.is_err(), "decoded a negative array element: {result:?}");
                }

                #[tokio::test]
                #[ignore = "requires DATABASE_URL"]
                async fn negative_is_decode_error() {
                    let mut conn = connect().await;
                    let err = diesel::select(diesel::dsl::sql::<$sql_type>(concat!(
                        "(-1)::",
                        $pg_type
                    )))
                    .get_result::<$type>(&mut conn)
                    .await
                    .unwrap_err();
                    let diesel::result::Error::DeserializationError(err) = err else {
                        panic!("expected a deserialization error, got {err:?}");
                    };
                    let source = err.source();
                    assert!(
                        source.is_some_and(|e| e.is::<TryFromIntError>()),
                        "unexpected error source: {err:?}"
                    );
                }

                #[tokio::test]
                #[ignore = "requires DATABASE_URL"]
                async fn other_width_is_decode_error() {
                    let mut conn = connect().await;
                    let err = diesel::select(diesel::dsl::sql::<$sql_type>(concat!(
                        "1::",
                        $other_pg_type
                    )))
                    .get_result::<$type>(&mut conn)
                    .await
                    .unwrap_err();
                    assert!(
                        matches!(err, diesel::result::Error::DeserializationError(_)),
                        "expected a deserialization error, got {err:?}"
                    );
                }
            }
        )*
    }
}

diesel_postgres_tests! {
    U15, i16, SmallInt, "INT2", "INT4", u15,
    U31, i32, Integer, "INT4", "INT8", u31,
    U63, i64, BigInt, "INT8", "INT2", u63
}
