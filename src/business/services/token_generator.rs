#[cfg(test)]
pub mod token_generator_double;

use crate::business::{entities::user::User, error::TokenGeneratorError};

#[cfg(test)]
pub(crate) use token_generator_double::TokenGeneratorDouble;

pub type TokenGeneratorResult<T> = Result<T, TokenGeneratorError>;

/// What a token identifies, as presented by the user's presenter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenSubject {
    pub username: String,
}

pub trait TokenGenerator: Send + Sync {
    fn generate_for(&self, user: &User) -> TokenGeneratorResult<String>;
}
