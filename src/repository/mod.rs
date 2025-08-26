use async_trait::async_trait;

use crate::BoxedError;

pub mod account;
pub mod register;
pub mod user;

#[async_trait]
pub trait TransactionStart<T: ?Sized>: Send + Sync + 'static {
    async fn begin(&self) -> Result<Box<T>, BoxedError>;
}

#[async_trait]
pub trait Transaction: Send + Sync + 'static {
    async fn commit(&self) -> Result<(), BoxedError>;
    async fn rollback(&self) -> Result<(), BoxedError>;
}
