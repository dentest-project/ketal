use super::Mail;

pub struct ResetPasswordRequestMail {
    reset_password_link: String,
}

impl ResetPasswordRequestMail {
    pub fn new(reset_password_link: String) -> Self {
        Self {
            reset_password_link,
        }
    }
}

impl Mail for ResetPasswordRequestMail {
    fn subject(&self) -> String {
        "Dentest: reset your password".to_owned()
    }

    fn plain(&self) -> String {
        format!(
            "Hello,\n\n\
             Click on the following link in order to reset your password: {}\n\n\
             Have a nice day!",
            self.reset_password_link
        )
    }
}
