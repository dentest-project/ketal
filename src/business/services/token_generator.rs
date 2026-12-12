#[cfg(test)]
pub mod fake_token_generator;

use crate::business::{entities::user::User, error::TokenGeneratorError};

#[cfg(test)]
pub(crate) use fake_token_generator::FakeTokenGenerator;

pub type TokenGeneratorResult<T> = Result<T, TokenGeneratorError>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenSubject {
    pub username: String,
}

pub trait TokenGenerator: Send + Sync {
    fn generate_for(&self, user: &User) -> TokenGeneratorResult<String>;
}
