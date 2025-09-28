use sqlorm::Pool;

pub mod user;

#[derive(Clone)]
pub struct PostgresDB {
    pool: Pool,
}

impl PostgresDB {
    pub fn new(pool: Pool) -> Self {
        PostgresDB { pool }
    }
}
