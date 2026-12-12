use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Debug, Default)]
pub(crate) struct Names {
    identifiers_by_name: BTreeMap<String, Vec<Uuid>>,
    names_by_identifier: BTreeMap<Uuid, String>,
}

impl Names {
    pub(crate) fn remember(&mut self, name: &str, identifier: Uuid) {
        let identifiers = self.identifiers_by_name.entry(name.to_owned()).or_default();
        if !identifiers.contains(&identifier) {
            identifiers.push(identifier);
        }
        self.names_by_identifier
            .entry(identifier)
            .or_insert_with(|| name.to_owned());
    }

    pub(crate) fn identifier_of(&self, name: &str) -> Result<Uuid, String> {
        match self.identifiers_by_name.get(name).map(Vec::as_slice) {
            Some([identifier]) => Ok(*identifier),
            Some([]) | None => Err(format!("Nothing is named \"{name}\"")),
            Some(_) => Err(format!("Several things are named \"{name}\"")),
        }
    }

    pub(crate) fn name_of(&self, identifier: &str) -> Option<&str> {
        let identifier = Uuid::parse_str(identifier).ok()?;

        self.names_by_identifier
            .get(&identifier)
            .map(String::as_str)
    }
}
