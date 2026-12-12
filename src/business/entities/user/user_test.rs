use crate::business::{
    EntityBuilder, entities::user::UserBuilder, error::ResetPasswordRequestTooEarlyError,
    services::password_decoder::PasswordDecoderDouble,
};
use std::time::{Duration, SystemTime};
use uuid::Uuid;

/// Test-only readers: production code never reads these core properties outside the
/// user module (gateways and presenters are part of it).
impl super::User {
    pub(crate) fn id(&self) -> Uuid {
        self.id
    }

    pub(crate) fn username(&self) -> &str {
        &self.username
    }

    pub(crate) fn email(&self) -> &str {
        &self.email
    }

    pub(crate) fn password(&self) -> &str {
        &self.password
    }

    pub(crate) fn reset_password_code(&self) -> Option<&str> {
        self.reset_password_code.as_deref()
    }
}

#[test]
fn defines_reset_password_code_and_updates_last_request_date() {
    let mut user = UserBuilder::init().build();
    let before = SystemTime::now();

    user.define_reset_password_code("reset-code".to_owned());

    let after = SystemTime::now();

    assert_eq!(user.reset_password_code(), Some("reset-code"));
    assert!(matches!(
        user.last_reset_password_request,
        Some(last_request) if last_request >= before && last_request <= after
    ));
}

#[test]
fn allows_a_password_reset_request_when_no_request_was_made() {
    let user = UserBuilder::init().build();

    assert_eq!(user.ensure_can_request_password_reset(), Ok(()));
}

#[test]
fn allows_a_password_reset_request_after_two_hours() {
    let mut user = UserBuilder::init().build();
    user.last_reset_password_request = Some(SystemTime::now() - Duration::from_secs(121 * 60));

    assert_eq!(user.ensure_can_request_password_reset(), Ok(()));
}

#[test]
fn rejects_a_password_reset_request_with_the_remaining_cooldown_minutes() {
    let mut user = UserBuilder::init().build();
    user.last_reset_password_request = Some(SystemTime::now() - Duration::from_secs(30 * 60));

    assert_eq!(
        user.ensure_can_request_password_reset(),
        Err(ResetPasswordRequestTooEarlyError::new(90))
    );
}

#[test]
fn checks_a_password_against_the_stored_encoded_password() -> Result<(), Box<dyn std::error::Error>>
{
    let user = UserBuilder::init()
        .with_password("encoded-password".to_owned())
        .build();
    let password_decoder = PasswordDecoderDouble::matching(true);

    assert!(user.has_password("secret123", &password_decoder)?);
    assert_eq!(
        password_decoder.received_matches(),
        vec![("secret123".to_owned(), "encoded-password".to_owned())]
    );
    Ok(())
}

#[test]
fn resets_password_and_consumes_reset_password_code() {
    let mut user = UserBuilder::init()
        .with_password("old-password".to_owned())
        .build();
    user.define_reset_password_code("reset-password-code".to_owned());

    user.reset_password("new-password".to_owned());

    assert_eq!(user.password(), "new-password");
    assert_eq!(user.reset_password_code(), None);
}

#[test]
fn updates_personal_information_without_changing_an_omitted_password() {
    let mut user = UserBuilder::init()
        .with_username("old-username".to_owned())
        .with_email("old-email@example.com".to_owned())
        .with_password("old-password".to_owned())
        .build();

    user.update_personal_information(
        "new-username".to_owned(),
        "new-email@example.com".to_owned(),
        None,
    );

    assert_eq!(user.username(), "new-username");
    assert_eq!(user.email(), "new-email@example.com");
    assert_eq!(user.password(), "old-password");
}

#[test]
fn updates_personal_information_with_a_new_password() {
    let mut user = UserBuilder::init()
        .with_password("old-password".to_owned())
        .build();

    user.update_personal_information(
        "new-username".to_owned(),
        "new-email@example.com".to_owned(),
        Some("new-password".to_owned()),
    );

    assert_eq!(user.password(), "new-password");
}
