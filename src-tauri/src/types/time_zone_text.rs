use diesel::prelude::*;
use diesel::serialize::ToSql;
use diesel::deserialize::FromSql;
use diesel::sql_types::Text;
use diesel::sqlite::Sqlite;
use diesel::FromSqlRow;

#[derive(Debug, Clone, FromSqlRow)]
#[diesel(sql_type = Text)]
pub struct TimeZoneText(pub jiff::tz::TimeZone);

impl From<TimeZoneText> for jiff::tz::TimeZone {
    fn from(v: TimeZoneText) -> Self {
        v.0
    }
}

impl FromSql<Text, Sqlite> for TimeZoneText {
    fn from_sql(bytes: diesel::sqlite::SqliteValue<'_, '_, '_>) -> diesel::deserialize::Result<Self> {
        let s = <String as FromSql<Text, Sqlite>>::from_sql(bytes)?;
        Ok(TimeZoneText(jiff::tz::TimeZone::get(&s)?))
    }
}