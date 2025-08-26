use async_trait::async_trait;
use sqlx::PgConnection;

use crate::{
    postgres::{Database, TransactionHandle},
    repository::{
        user::{InsertUserQuery, User, UserInsertTransaction},
        TransactionStart,
    },
    BoxedError,
};

#[async_trait]
impl InsertUserQuery for Database {
    async fn insert_user(&self, user: &User) -> Result<User, BoxedError> {
        println!("user: {:?}", user);

        let mut conn = self.pool.acquire().await?;

        insert_user_query(&mut conn, user).await
    }
}

impl UserInsertTransaction for TransactionHandle {}

#[async_trait]
impl TransactionStart<dyn UserInsertTransaction> for Database {
    async fn begin(&self) -> Result<Box<dyn UserInsertTransaction>, BoxedError> {
        let tx = self.begin().await?;

        Ok(Box::new(tx))
    }
}

pub async fn insert_user_query(conn: &mut PgConnection, user: &User) -> Result<User, BoxedError> {
    let result: User = sqlx::query_as("select * from users")
        .bind(user.id)
        .bind(&user.name)
        .fetch_one(conn)
        .await?;

    Ok(result)
}
