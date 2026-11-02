//! Round-trips against a real Postgres.
//!
//! Run with `DATABASE_URL=postgres://... cargo test --all-features -- --ignored`.

use naphta::{U15, U31, U63, error::TryFromIntError};
use sqlx::{Connection, PgConnection};

async fn connect() -> PgConnection {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    PgConnection::connect(&url).await.unwrap()
}

macro_rules! sqlx_postgres_tests {
    ($($type:ident, $inner_signed:ident, $sql_type:literal, $other_sql_type:literal, $test_mod:ident),*) => {
        $(
            mod $test_mod {
                use super::*;

                #[tokio::test]
                #[ignore = "requires DATABASE_URL"]
                async fn round_trip() {
                    let mut conn = connect().await;
                    for value in [$type::MIN, $type::new(1).unwrap(), $type::MAX] {
                        let decoded: $type = sqlx::query_scalar("SELECT $1")
                            .bind(value)
                            .fetch_one(&mut conn)
                            .await
                            .unwrap();
                        assert_eq!(value, decoded);
                    }
                }

                #[tokio::test]
                #[ignore = "requires DATABASE_URL"]
                async fn stored_as_signed() {
                    let mut conn = connect().await;
                    let sql = format!("SELECT $1 = {}::{}", $type::MAX, $sql_type);
                    let equal: bool = sqlx::query_scalar(&sql)
                        .bind($type::MAX)
                        .fetch_one(&mut conn)
                        .await
                        .unwrap();
                    assert!(equal);

                    let decoded: $type = sqlx::query_scalar(&format!("SELECT {}::{}", $inner_signed::MAX, $sql_type))
                        .fetch_one(&mut conn)
                        .await
                        .unwrap();
                    assert_eq!($type::MAX, decoded);
                }

                #[tokio::test]
                #[ignore = "requires DATABASE_URL"]
                async fn null() {
                    let mut conn = connect().await;
                    let decoded: Option<$type> = sqlx::query_scalar("SELECT $1")
                        .bind(None::<$type>)
                        .fetch_one(&mut conn)
                        .await
                        .unwrap();
                    assert_eq!(None, decoded);

                    let decoded: Option<$type> = sqlx::query_scalar(&format!("SELECT NULL::{}", $sql_type))
                        .fetch_one(&mut conn)
                        .await
                        .unwrap();
                    assert_eq!(None, decoded);
                }

                #[tokio::test]
                #[ignore = "requires DATABASE_URL"]
                async fn array() {
                    let mut conn = connect().await;
                    let values = vec![$type::MIN, $type::MAX];
                    let decoded: Vec<$type> = sqlx::query_scalar("SELECT $1")
                        .bind(&values)
                        .fetch_one(&mut conn)
                        .await
                        .unwrap();
                    assert_eq!(values, decoded);

                    let result = sqlx::query_scalar::<_, Vec<$type>>(&format!("SELECT ARRAY[0, -1]::{}[]", $sql_type))
                        .fetch_one(&mut conn)
                        .await;
                    assert!(result.is_err(), "decoded a negative array element: {result:?}");
                }

                #[tokio::test]
                #[ignore = "requires DATABASE_URL"]
                async fn negative_is_decode_error() {
                    let mut conn = connect().await;
                    let err = sqlx::query_scalar::<_, $type>(&format!("SELECT (-1)::{}", $sql_type))
                        .fetch_one(&mut conn)
                        .await
                        .unwrap_err();
                    let sqlx::Error::ColumnDecode { source, .. } = err else {
                        panic!("expected a column decode error, got {err:?}");
                    };
                    assert!(source.is::<TryFromIntError>(), "unexpected error source: {source:?}");
                }

                #[tokio::test]
                #[ignore = "requires DATABASE_URL"]
                async fn other_width_is_decode_error() {
                    let mut conn = connect().await;
                    let err = sqlx::query_scalar::<_, $type>(&format!("SELECT 1::{}", $other_sql_type))
                        .fetch_one(&mut conn)
                        .await
                        .unwrap_err();
                    assert!(
                        matches!(err, sqlx::Error::ColumnDecode { .. }),
                        "expected a column decode error, got {err:?}"
                    );
                }
            }
        )*
    }
}

sqlx_postgres_tests! {
    U15, i16, "INT2", "INT4", u15,
    U31, i32, "INT4", "INT8", u31,
    U63, i64, "INT8", "INT2", u63
}
