use super::Assistant;

impl Assistant {
    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    pub(crate) fn redirect_uris(&self) -> &[String] {
        &self.redirect_uris
    }
}
