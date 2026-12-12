use super::Mail;

#[derive(Default)]
pub struct ResetPasswordMail;

impl ResetPasswordMail {
    pub fn new() -> Self {
        Self
    }
}

impl Mail for ResetPasswordMail {
    fn subject(&self) -> String {
        "Dentest: confirmation, password reset".to_owned()
    }

    fn plain(&self) -> String {
        "Hello,\n\n\
         Your password has been reset on Dentest!\n\n\
         Have a nice day!"
            .to_owned()
    }
}
