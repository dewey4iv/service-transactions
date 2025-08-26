pub mod account;
pub mod register;
pub mod user;

use std::sync::Arc;

use async_trait::async_trait;
use sqlx::{PgPool, PgTransaction};
use tokio::sync::Mutex;

use crate::{repository::Transaction, BoxedError};

pub struct Database {
    pool: PgPool,
}

impl Database {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn begin(&self) -> Result<TransactionHandle, BoxedError> {
        let tx = self.pool.begin().await?;

        let tx = TransactionHandle {
            tx: Arc::new(Mutex::new(Some(tx))),
        };

        Ok(tx)
    }
}

pub struct TransactionHandle {
    tx: Arc<Mutex<Option<PgTransaction<'static>>>>,
}

#[async_trait]
impl Transaction for TransactionHandle {
    async fn commit(&self) -> Result<(), BoxedError> {
        let tx = self.tx.lock().await.take().unwrap();

        tx.commit().await?;

        Ok(())
    }

    async fn rollback(&self) -> Result<(), BoxedError> {
        let tx = self.tx.lock().await.take().unwrap();

        tx.rollback().await?;

        Ok(())
    }
}
