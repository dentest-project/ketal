use super::Mail;

pub struct RegisterMail {
    username: String,
}

impl RegisterMail {
    pub fn new(username: String) -> Self {
        Self { username }
    }
}

impl Mail for RegisterMail {
    fn subject(&self) -> String {
        "Welcome on Dentest!".to_owned()
    }

    fn plain(&self) -> String {
        format!(
            "Welcome on Dentest!\n\n\
             You are now a user of a platform on which you'll be able to write, read, pull and execute Gherkin features, in order to specify, validate and document your application.\n\n\
             Your username is: {}\n\n\
             Enjoy ;)",
            self.username
        )
    }
}
