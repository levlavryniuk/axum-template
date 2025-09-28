use crate::{
    adapters::repo::PostgresDB,
    app_error::{AppError, AppResult},
    entities::user::User,
    services::user::UserRepo,
};
use async_trait::async_trait;

#[async_trait]
impl UserRepo for PostgresDB {
    async fn create_user(&self, username: &str, email: &str, password_hash: &str) -> AppResult<()> {
        let user = User {
            username: username.to_string(),
            password_hash: password_hash.to_string(),
            email: email.to_string(),
            ..Default::default()
        };

        user.insert(&self.pool).await.map_err(AppError::Database)?;

        Ok(())
    }
}
