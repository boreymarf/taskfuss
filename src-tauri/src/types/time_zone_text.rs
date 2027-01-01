use diesel::deserialize::FromSql;
use diesel::prelude::*;
use diesel::serialize::ToSql;
use diesel::sql_types::Text;
use diesel::sqlite::Sqlite;
use diesel::{AsExpression, FromSqlRow};
use jiff::tz::TimeZone;

#[derive(Debug, Clone, AsExpression, FromSqlRow)]
#[diesel(sql_type = Text)]
pub struct TimeZoneText(pub TimeZone);

impl From<TimeZone> for TimeZoneText {
    fn from(tz: TimeZone) -> Self {
        TimeZoneText(tz)
    }
}

impl From<TimeZoneText> for TimeZone {
    fn from(v: TimeZoneText) -> Self {
        v.0
    }
}

impl ToSql<Text, Sqlite> for TimeZoneText {
    fn to_sql<'b>(
        &'b self,
        out: &mut diesel::serialize::Output<'b, '_, Sqlite>,
    ) -> diesel::serialize::Result {
        match self.0.iana_name() {
            Some(name) => {
                out.set_value(name);
                Ok(diesel::serialize::IsNull::No)
            }
            None => Err("TimeZone does not have an IANA identifier".into()),
        }
    }
}

impl FromSql<Text, Sqlite> for TimeZoneText {
    fn from_sql(
        bytes: diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> diesel::deserialize::Result<Self> {
        let s = <String as FromSql<Text, Sqlite>>::from_sql(bytes)?;
        Ok(TimeZoneText(TimeZone::get(&s)?))
    }
}