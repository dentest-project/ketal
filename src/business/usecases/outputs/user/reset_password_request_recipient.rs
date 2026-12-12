#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResetPasswordRequestRecipient {
    pub email: String,
    pub reset_password_code: Option<String>,
}
