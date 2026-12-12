/// What notifying a user about their reset password request needs, read through the user
/// presenter. It carries the secret reset password code, so it is never returned to a client.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResetPasswordRequestRecipient {
    pub email: String,
    pub reset_password_code: Option<String>,
}
