use diesel::prelude::*;
use diesel::sql_types::Text;
use diesel::sqlite::Sqlite;
use diesel::serialize::ToSql;
use diesel::deserialize::FromSql;
use diesel::{AsExpression, FromSqlRow};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, AsExpression, FromSqlRow)]
#[diesel(sql_type = Text)]
pub struct UuidText(pub Uuid);

impl From<Uuid> for UuidText {
    fn from(u: Uuid) -> Self {
        UuidText(u)
    }
}

impl From<UuidText> for Uuid {
    fn from(u: UuidText) -> Self {
        u.0
    }
}

impl ToSql<Text, Sqlite> for UuidText {
    fn to_sql<'b>(
        &'b self,
        out: &mut diesel::serialize::Output<'b, '_, Sqlite>,
    ) -> diesel::serialize::Result {

        out.set_value(self.0.to_string());
        Ok(diesel::serialize::IsNull::No)

    }
}


impl FromSql<Text, Sqlite> for UuidText {
    fn from_sql(
        bytes: diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> diesel::deserialize::Result<Self> {

        let s: String = <String as FromSql<Text, Sqlite>>::from_sql(bytes)?;
        Ok(UuidText(Uuid::parse_str(&s)?))
        
    }
}