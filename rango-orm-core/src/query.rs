impl SqlValue {
    /// True for every typed NULL variant.
    pub fn is_null(&self) -> bool {
        matches!(
            self,
            SqlValue::NullBool
                | SqlValue::NullSmallInt
                | SqlValue::NullInt
                | SqlValue::NullBigInt
                | SqlValue::NullFloat
                | SqlValue::NullDouble
                | SqlValue::NullDecimal
                | SqlValue::NullText
                | SqlValue::NullBytes
                | SqlValue::NullUuid
                | SqlValue::NullDateTime
                | SqlValue::NullDate
                | SqlValue::NullTime
                | SqlValue::NullJson
                | SqlValue::NullVector
        )
    }
}

/// A SQL-compatible value — used to bind field values to queries
/// without requiring sqlx as a direct dependency of rango-orm-core.
#[derive(Debug, Clone, PartialEq)]
pub enum SqlValue {
    // Typed nulls — carry the column type so the DB can infer correctly.
    NullBool,
    NullSmallInt,
    NullInt,
    NullBigInt,
    NullFloat,
    NullDouble,
    NullDecimal,
    NullText,
    NullBytes,
    NullUuid,
    NullDateTime,
    NullDate,
    NullTime,
    NullJson,
    NullVector,
    // Non-null values
    Bool(bool),
    SmallInt(i16),
    Int(i32),
    BigInt(i64),
    Float(f32),
    Double(f64),
    Decimal(rust_decimal::Decimal),
    Text(String),
    Bytes(Vec<u8>),
    Uuid(uuid::Uuid),
    DateTime(time::OffsetDateTime),
    Date(time::Date),
    Time(time::Time),
    Json(serde_json::Value),
    /// pgvector `vector`; PostgreSQL only.
    Vector(Vec<f32>),
}

/// Implemented by field types — converts to a SQL-bindable value.
pub trait ToSqlValue {
    fn to_sql_value(&self) -> SqlValue;
}

// ─── From<T> conversions for SqlValue ────────────────────────────────────────

impl From<&str> for SqlValue {
    fn from(s: &str) -> Self {
        SqlValue::Text(s.to_string())
    }
}
impl From<String> for SqlValue {
    fn from(s: String) -> Self {
        SqlValue::Text(s)
    }
}
impl From<bool> for SqlValue {
    fn from(v: bool) -> Self {
        SqlValue::Bool(v)
    }
}
impl From<i16> for SqlValue {
    fn from(v: i16) -> Self {
        SqlValue::SmallInt(v)
    }
}
impl From<i32> for SqlValue {
    fn from(v: i32) -> Self {
        SqlValue::Int(v)
    }
}
impl From<i64> for SqlValue {
    fn from(v: i64) -> Self {
        SqlValue::BigInt(v)
    }
}
impl From<f32> for SqlValue {
    fn from(v: f32) -> Self {
        SqlValue::Float(v)
    }
}
impl From<f64> for SqlValue {
    fn from(v: f64) -> Self {
        SqlValue::Double(v)
    }
}
impl From<rust_decimal::Decimal> for SqlValue {
    fn from(v: rust_decimal::Decimal) -> Self {
        SqlValue::Decimal(v)
    }
}
impl From<uuid::Uuid> for SqlValue {
    fn from(v: uuid::Uuid) -> Self {
        SqlValue::Uuid(v)
    }
}
impl From<time::OffsetDateTime> for SqlValue {
    fn from(v: time::OffsetDateTime) -> Self {
        SqlValue::DateTime(v)
    }
}
impl From<time::Date> for SqlValue {
    fn from(v: time::Date) -> Self {
        SqlValue::Date(v)
    }
}
impl From<time::Time> for SqlValue {
    fn from(v: time::Time) -> Self {
        SqlValue::Time(v)
    }
}
impl From<Vec<u8>> for SqlValue {
    fn from(v: Vec<u8>) -> Self {
        SqlValue::Bytes(v)
    }
}
impl From<serde_json::Value> for SqlValue {
    fn from(v: serde_json::Value) -> Self {
        SqlValue::Json(v)
    }
}

/// Marker trait — implemented by #[derive(Model)] to enable filter() method.
/// The actual QueryBuilder is in rango-orm-postgres to avoid circular deps.
pub trait Filterable: Sized {}

/// Implemented by `#[derive(Model)]` — provides field names + values for INSERT/UPDATE.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be written to the database",
    note = "add `#[derive(Model)]` (or `#[rango::model]`) to `{Self}`"
)]
pub trait ModelValues {
    /// Returns (column_name, value) pairs for all non-PK fields.
    fn field_values(&self) -> Vec<(&'static str, SqlValue)>;

    /// Returns the primary key value.
    fn pk_value(&self) -> SqlValue;

    /// Returns the primary key column name.
    fn pk_column() -> &'static str;

    /// Stores a database-generated primary key (auto-increment PKs only; no-op otherwise).
    /// Used by backends without `RETURNING` (MySQL).
    fn set_generated_pk(&mut self, _id: i64) {}
}

/// Columns and values to INSERT for `model`. A NULL primary key (an unsaved
/// `FieldAutoInt` / `FieldAutoBigInt`) is left out so the database generates it.
pub fn insert_values<M: ModelValues>(model: &M) -> Vec<(&'static str, SqlValue)> {
    let pk = model.pk_value();
    let fields = model.field_values();
    let mut values = Vec::with_capacity(fields.len() + 1);
    if !pk.is_null() {
        values.push((M::pk_column(), pk));
    }
    values.extend(fields);
    values
}

/// Quote a SQL identifier (table or column name), doubling embedded `"`.
/// Valid for PostgreSQL and SQLite.
pub fn quote_ident(ident: &str) -> String {
    format!("\"{}\"", ident.replace('"', "\"\""))
}

/// Quote a MySQL / MariaDB identifier with backticks, doubling embedded `` ` ``.
pub fn quote_ident_mysql(ident: &str) -> String {
    format!("`{}`", ident.replace('`', "``"))
}

/// Quote a SurrealQL identifier (table or field name) with backticks. SurrealQL escapes
/// with a backslash, not by doubling: `\` and `` ` `` become `\\` and ``\` ``.
pub fn quote_ident_surreal(ident: &str) -> String {
    format!("`{}`", ident.replace('\\', "\\\\").replace('`', "\\`"))
}

/// Name of the SurrealDB sequence that numbers the auto-increment primary key `pk` of `table`
/// (`FieldAutoInt` / `FieldAutoBigInt`), shared by the backend and `rango makemigrations`.
#[doc(hidden)]
pub fn surreal_sequence_name(table: &str, pk: &str) -> String {
    format!("{table}_{pk}_seq")
}

/// Quote a SurrealQL string literal with single quotes (`\` and `'` backslash-escaped).
/// Only for developer-controlled names (table names inside `type::record(..)`); values
/// are always bound.
#[doc(hidden)]
pub fn quote_str_surreal(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
}

#[cfg(test)]
mod quote_ident_tests {
    use super::{quote_ident, quote_ident_mysql, quote_ident_surreal, quote_str_surreal};

    #[test]
    fn test_quote_ident_surreal_escapes_with_backslash() {
        assert_eq!(quote_ident_surreal("user"), "`user`");
        assert_eq!(quote_ident_surreal("a`b"), "`a\\`b`");
        assert_eq!(
            quote_ident_surreal("a\\`; REMOVE TABLE x; --"),
            "`a\\\\\\`; REMOVE TABLE x; --`"
        );
        assert_eq!(quote_str_surreal("it's\\"), "'it\\'s\\\\'");
    }

    #[test]
    fn test_quote_ident_mysql_escapes_backticks() {
        assert_eq!(quote_ident_mysql("user"), "`user`");
        assert_eq!(
            quote_ident_mysql("a`; DROP TABLE x; --"),
            "`a``; DROP TABLE x; --`"
        );
    }

    #[test]
    fn test_quote_ident_escapes_double_quotes() {
        assert_eq!(quote_ident("name"), "\"name\"");
        assert_eq!(
            quote_ident("a\"; DROP TABLE x; --"),
            "\"a\"\"; DROP TABLE x; --\""
        );
    }
}
