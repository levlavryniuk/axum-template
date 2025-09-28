pub mod interface;
pub use interface::*;

use secrecy::{ExposeSecret, SecretString};
use tracing::{info, instrument};

use crate::app_error::AppResult;

impl interface::UserService {
    #[instrument(skip(self))]
    pub async fn add(&self, username: &str, email: &str, password: &SecretString) -> AppResult<()> {
        info!("Adding user...");

        let hash = &self.hasher.hash_password(password.expose_secret())?;
        self.repo.create_user(username, email, hash).await?;

        info!("Adding user finished.");

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use std::sync::Arc;

    use async_trait::async_trait;
    use interface::{UserCredentialsHasher, UserRepo, UserService};

    use super::*;

    struct MockUserRepo;

    #[async_trait]
    impl UserRepo for MockUserRepo {
        async fn create_user(
            &self,
            username: &str,
            email: &str,
            _password_hash: &str,
        ) -> AppResult<()> {
            assert_eq!(username, "testuser");
            assert_eq!(email, "testuser@gmail.com");

            Ok(())
        }
    }

    struct MockUserCredentialsHasher;

    impl UserCredentialsHasher for MockUserCredentialsHasher {
        fn hash_password(&self, password: &str) -> AppResult<String> {
            Ok(format!("{}_hash", password))
        }
    }

    #[tokio::test]
    async fn add_user_works() {
        let user_service =
            UserService::new(Arc::new(MockUserCredentialsHasher), Arc::new(MockUserRepo));

        let result = user_service
            .add("testuser", "testuser@gmail.com", &"testuser_pw".into())
            .await;

        assert!(result.is_ok());
    }
}
