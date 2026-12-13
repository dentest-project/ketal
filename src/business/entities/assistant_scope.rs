use crate::business::error::UnsupportedScopeError;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AssistantScope {
    Read,
    Write,
}

impl AssistantScope {
    pub(crate) fn requested_in(scope: Option<&str>) -> Result<Vec<Self>, UnsupportedScopeError> {
        let mut scopes = scope
            .unwrap_or_default()
            .split_whitespace()
            .map(Self::named)
            .collect::<Result<Vec<_>, _>>()?;
        if scopes.is_empty() {
            scopes = vec![Self::Read, Self::Write];
        }
        scopes.sort();
        scopes.dedup();

        Ok(scopes)
    }

    pub(crate) fn spelled(scopes: &[Self]) -> String {
        scopes
            .iter()
            .map(|scope| scope.name())
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
        }
    }

    fn named(name: &str) -> Result<Self, UnsupportedScopeError> {
        match name {
            "read" => Ok(Self::Read),
            "write" => Ok(Self::Write),
            _ => Err(UnsupportedScopeError),
        }
    }
}
