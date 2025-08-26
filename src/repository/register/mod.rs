use std::sync::Arc;

use crate::repository::{
    account::InsertAccountQuery, user::InsertUserQuery, Transaction, TransactionStart,
};

pub type RegisterQueries = Arc<dyn TransactionStart<dyn RegisterTransaction>>;

pub trait RegisterTransaction:
    Transaction + InsertUserQuery + InsertAccountQuery + Send + Sync + 'static
{
}
