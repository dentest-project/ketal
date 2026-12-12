pub mod sqlx_transaction_manager;

use crate::business::error::{GatewayError, UnexpectedError};
use sqlx_transaction_manager::SqlxTransactionConnection;
use std::{
    future::Future,
    pin::Pin,
    sync::{Arc, OnceLock},
};

static DEFAULT_TRANSACTION_MANAGER: OnceLock<Arc<dyn TransactionManager>> = OnceLock::new();

pub(crate) fn configure_postgres_transactions() {
    DEFAULT_TRANSACTION_MANAGER
        .get_or_init(|| Arc::new(sqlx_transaction_manager::SqlxTransactionManager));
}

#[derive(Debug, thiserror::Error)]
pub enum TransactionError {
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

impl From<sqlx::Error> for TransactionError {
    fn from(error: sqlx::Error) -> Self {
        Self::Gateway(error.into())
    }
}

impl TransactionError {
    fn into_use_case_error<E>(self) -> E
    where
        E: From<GatewayError> + From<UnexpectedError>,
    {
        match self {
            Self::Gateway(error) => error.into(),
            Self::Unexpected(error) => error.into(),
        }
    }
}

pub type TransactionFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, TransactionError>> + Send + 'a>>;

pub trait TransactionManager: Send + Sync {
    fn begin(&self) -> TransactionFuture<'_, Arc<dyn Transaction>>;
}

pub trait Transaction: Send + Sync {
    fn connection(&self) -> Result<SqlxTransactionConnection, UnexpectedError>;
    fn commit(self: Arc<Self>) -> TransactionFuture<'static, ()>;
    fn rollback(self: Arc<Self>) -> TransactionFuture<'static, ()>;
}

tokio::task_local! {
    static CURRENT_TRANSACTION: Arc<dyn Transaction>;
}

#[cfg(test)]
thread_local! {
    static THREAD_TRANSACTION_MANAGER: std::cell::RefCell<Option<Arc<dyn TransactionManager>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(all(test, feature = "sqlx-acceptance"))]
pub(crate) fn manage_transactions_of_this_thread_with(manager: Arc<dyn TransactionManager>) {
    THREAD_TRANSACTION_MANAGER.with(|current| current.replace(Some(manager)));
}

#[cfg(test)]
fn transaction_manager() -> Option<Arc<dyn TransactionManager>> {
    THREAD_TRANSACTION_MANAGER.with(|current| current.borrow().clone())
}

#[cfg(not(test))]
fn transaction_manager() -> Option<Arc<dyn TransactionManager>> {
    DEFAULT_TRANSACTION_MANAGER.get().cloned()
}

pub(crate) fn current_transaction() -> Result<Arc<dyn Transaction>, UnexpectedError> {
    CURRENT_TRANSACTION
        .try_with(Arc::clone)
        .map_err(|_| UnexpectedError)
}

pub(crate) async fn run_in_transaction<T, E>(
    operation: impl Future<Output = Result<T, E>>,
) -> Result<T, E>
where
    E: From<GatewayError> + From<UnexpectedError>,
{
    if CURRENT_TRANSACTION.try_with(|_| ()).is_ok() {
        return operation.await;
    }

    #[cfg(test)]
    let Some(manager) = transaction_manager() else {
        return operation.await;
    };

    #[cfg(not(test))]
    let manager = transaction_manager().ok_or(UnexpectedError)?;

    let transaction = manager
        .begin()
        .await
        .map_err(TransactionError::into_use_case_error::<E>)?;
    let result = CURRENT_TRANSACTION
        .scope(Arc::clone(&transaction), operation)
        .await;

    match result {
        Ok(output) => {
            transaction
                .commit()
                .await
                .map_err(TransactionError::into_use_case_error::<E>)?;
            Ok(output)
        }
        Err(error) => {
            transaction
                .rollback()
                .await
                .map_err(TransactionError::into_use_case_error::<E>)?;
            Err(error)
        }
    }
}
