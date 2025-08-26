use uuid::Uuid;

use crate::{
    repository::{
        account::Account,
        register::RegisterQueries,
        user::{User, UserInsertQueries},
    },
    BoxedError,
};

pub async fn register(repo: RegisterQueries, params: &User) -> Result<(), BoxedError> {
    let tx = repo.begin().await?;

    let user = tx.insert_user(params).await?;

    let _account = tx
        .insert_account(&Account {
            id: Uuid::new_v4(),
            user_id: user.id,
        })
        .await?;

    tx.commit().await?;

    Ok(())
}

pub async fn insert_user(repo: UserInsertQueries, params: &User) -> Result<(), BoxedError> {
    let tx = repo.begin().await?;

    let _user = tx.insert_user(params).await?;

    tx.commit().await?;

    Ok(())
}
