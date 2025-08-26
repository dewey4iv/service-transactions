use async_trait::async_trait;

use crate::{
    postgres::Database,
    repository::account::{Account, InsertAccountQuery},
    BoxedError,
};

#[async_trait]
impl InsertAccountQuery for Database {
    async fn insert_account(&self, account: &Account) -> Result<Account, BoxedError> {
        println!("account: {:?}", account);

        todo!()
    }
}
