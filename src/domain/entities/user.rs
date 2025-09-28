use sqlorm::table;
use uuid::Uuid;

#[table]
#[derive(Debug, Default)]
pub struct User {
    #[sql(pk)]
    pub id: Uuid,
    #[sql(unique)]
    pub email: String,
    pub username: String,
    pub password_hash: String,
    #[sql(timestamp(created_at, chrono::Utc::now().naive_utc()))]
    pub created_at: chrono::NaiveDateTime,
}
