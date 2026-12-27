use jiff::Timestamp;

#[derive(Debug, Clone)]
pub struct Session {
    pub id: i32,
    pub started_at: Timestamp,
}