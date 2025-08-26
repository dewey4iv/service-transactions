use async_trait::async_trait;
use uuid::Uuid;

use crate::BoxedError;

#[async_trait]
pub trait InsertAccountQuery: Send + Sync + 'static {
    async fn insert_account(&self, user: &Account) -> Result<Account, BoxedError>;
}

#[derive(Debug)]
pub struct Account {
    pub id: Uuid,
    pub user_id: Uuid,
}
