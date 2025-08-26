use async_trait::async_trait;

use crate::{
    postgres::{user::insert_user_query, Database, TransactionHandle},
    repository::{
        account::{Account, InsertAccountQuery},
        register::RegisterTransaction,
        user::{InsertUserQuery, User},
        TransactionStart,
    },
    BoxedError,
};

#[async_trait]
impl TransactionStart<dyn RegisterTransaction> for Database {
    async fn begin(&self) -> Result<Box<dyn RegisterTransaction>, BoxedError> {
        let tx = self.begin().await?;

        Ok(Box::new(tx))
    }
}

#[async_trait]
impl RegisterTransaction for TransactionHandle {}

#[async_trait]
impl InsertUserQuery for TransactionHandle {
    async fn insert_user(&self, user: &User) -> Result<User, BoxedError> {
        println!("user: {:?}", user);

        let mut tx = self.tx.lock().await;

        let Some(ref mut tx) = *tx else {
            return Err("no transaction".into());
        };

        insert_user_query(tx, user).await
    }
}

#[async_trait]
impl InsertAccountQuery for TransactionHandle {
    async fn insert_account(&self, account: &Account) -> Result<Account, BoxedError> {
        println!("account: {:?}", account);

        todo!()
    }
}
