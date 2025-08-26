use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::{
    repository::{Transaction, TransactionStart},
    BoxedError,
};

pub trait UserInsertTransaction: Transaction + InsertUserQuery + Send + Sync + 'static {}

#[async_trait]
pub trait InsertUserQuery: Send + Sync + 'static {
    async fn insert_user(&self, user: &User) -> Result<User, BoxedError>;
}

pub type UserInsertQueries = Arc<dyn TransactionStart<dyn UserInsertTransaction>>;

#[derive(Debug, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub name: String,
}
