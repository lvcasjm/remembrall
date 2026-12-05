use chrono::NaiveDateTime;

#[derive(Debug)]
pub struct Media {
    pub id: Option<i32>,
    pub title: String,
    pub description: String,
    pub completed_at: NaiveDateTime,
    pub category_id: i32,
}
