#![cfg(test)]

use super::{TokenGenerator, TokenGeneratorResult, TokenSubject};
use crate::business::entities::user::User;

#[derive(Default)]
pub(crate) struct FakeTokenGenerator;

impl TokenGenerator for FakeTokenGenerator {
    fn generate_for(&self, user: &User) -> TokenGeneratorResult<String> {
        let subject = TokenSubject::from(user);

        Ok(format!("token of {}", subject.username))
    }
}
