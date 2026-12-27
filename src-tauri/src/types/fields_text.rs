use diesel::deserialize::FromSql;
use diesel::prelude::*;
use diesel::serialize::ToSql;
use diesel::sql_types::Text;
use diesel::sqlite::Sqlite;
use diesel::{AsExpression, FromSqlRow};

use crate::domain::Fields;

/// Diesel wrapper that maps `Fields` (a `Vec<Field>` newtype) to/from
/// a `TEXT` column containing its JSON representation.
#[derive(Debug, Clone, AsExpression, FromSqlRow)]
#[diesel(sql_type = Text)]
pub struct FieldsText(pub Fields);

impl From<Fields> for FieldsText {
    fn from(f: Fields) -> Self {
        FieldsText(f)
    }
}

impl From<FieldsText> for Fields {
    fn from(f: FieldsText) -> Self {
        f.0
    }
}

impl ToSql<Text, Sqlite> for FieldsText {
    fn to_sql<'b>(
        &'b self,
        out: &mut diesel::serialize::Output<'b, '_, Sqlite>,
    ) -> diesel::serialize::Result {
        out.set_value(serde_json::to_string(&self.0)?);
        Ok(diesel::serialize::IsNull::No)
    }
}

impl FromSql<Text, Sqlite> for FieldsText {
    fn from_sql(
        bytes: diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> diesel::deserialize::Result<Self> {
        let s = <String as FromSql<Text, Sqlite>>::from_sql(bytes)?;
        Ok(FieldsText(serde_json::from_str(&s)?))
    }
}
