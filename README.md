# naphta

Unsigned integer types for SQL databases that only have signed integers.

`U15`, `U31` and `U63` hold the non-negative range of `i16`, `i32` and `i64`, so they are stored as `SMALLINT`, `INTEGER` and `BIGINT` without loss.

## Features

- `sqlx-postgres`: sqlx `Type`, `Encode` and `Decode` for Postgres, including `Option<T>` and arrays.
- `diesel-postgres`: diesel `FromSql`/`ToSql` for Postgres.
- `serde`: `Serialize` and `Deserialize`.

Postgres doesn't stop other clients from writing negative values, so add a `CHECK (col >= 0)` constraint to columns holding these types. Reading a negative value returns a decode error rather than a wrong number.

## Credits

The integer types, their diesel and serde implementations and their error types are copied from [benzina](https://github.com/M4SS-Code/benzina) 0.5.6, Copyright (c) 2025 M4SS Srl, used under the MIT license.

## License

MIT, see [LICENSE](LICENSE).
