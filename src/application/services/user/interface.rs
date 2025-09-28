use std::sync::Arc;

use sqlorm::async_trait;

use crate::app_error::AppResult;

#[async_trait]
pub trait UserRepo: Send + Sync {
    async fn create_user(&self, username: &str, email: &str, password_hash: &str) -> AppResult<()>;
}

pub trait UserCredentialsHasher: Send + Sync {
    fn hash_password(&self, password: &str) -> AppResult<String>;
}

#[derive(Clone)]
pub struct UserService {
    pub hasher: Arc<dyn UserCredentialsHasher>,
    pub repo: Arc<dyn UserRepo>,
}

impl UserService {
    pub fn new(hasher: Arc<dyn UserCredentialsHasher>, repo: Arc<dyn UserRepo>) -> Self {
        Self { hasher, repo }
    }
}
