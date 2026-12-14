use super::names::Names;
use serde_json::{Value, json};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SentencePart {
    pub(crate) kind: &'static str,
    pub(crate) content: String,
    pub(crate) strategy: Option<&'static str>,
    pub(crate) choices: Option<Vec<String>>,
    pub(crate) fake_data_type: Option<String>,
    pub(crate) fixture_element: Option<String>,
}

impl SentencePart {
    pub(crate) fn as_json(&self, id: Option<String>, names: &Names) -> Result<Value, String> {
        Ok(json!({
            "id": id,
            "type": self.kind,
            "content": self.content,
            "strategy": self.strategy,
            "choices": self.choices,
            "fakeDataType": self.fake_data_type,
            "fixtureElement": self.fixture_element_in(names)?,
        }))
    }

    pub(crate) fn fixture_element_in(&self, names: &Names) -> Result<Option<Value>, String> {
        let Some(member) = &self.fixture_element else {
            return Ok(None);
        };
        let (target_property, member) = match member.split_once(" through ") {
            Some((target_property, member)) => (Some(target_property), member),
            None => (None, member.as_str()),
        };
        let (entity, _) = member
            .split_once("'s ")
            .ok_or_else(|| format!("\"{member}\" should read Entity's member"))?;
        let target_property_id = target_property
            .map(|property| names.identifier_of(property))
            .transpose()?
            .map(|id| id.to_string());

        Ok(Some(json!({
            "entityId": names.identifier_of(entity)?.to_string(),
            "memberId": names.identifier_of(member)?.to_string(),
            "targetPropertyId": target_property_id,
        })))
    }
}

pub(crate) fn template_of(text: &str, names: &Names) -> Result<Value, String> {
    text.split(',')
        .map(param_of)
        .map(|column| match column.fake_data_type.as_deref() {
            Some("row_index") => Ok(json!({ "header": column.content, "strategy": "row_index" })),
            _ => match column.fixture_element_in(names)? {
                Some(fixture_element) => Ok(json!({
                    "header": column.content,
                    "strategy": column.strategy,
                    "fixtureElement": fixture_element,
                })),
                None => Ok(json!({
                    "header": column.content,
                    "strategy": column.strategy,
                    "choices": column.choices,
                    "fakeDataType": column.fake_data_type,
                })),
            },
        })
        .collect::<Result<Vec<_>, String>>()
        .map(Value::Array)
}

pub(crate) fn parts_of(sentence: &str) -> Result<Vec<SentencePart>, String> {
    let mut parts = Vec::new();
    let mut rest = sentence;

    while let Some(start) = rest.find('{') {
        push_words(&mut parts, &rest[..start]);
        let end = rest[start..]
            .find('}')
            .ok_or_else(|| format!("\"{sentence}\" has an unclosed parameter"))?;
        parts.push(param_of(&rest[start + 1..start + end]));
        rest = &rest[start + end + 1..];
    }
    push_words(&mut parts, rest);

    Ok(parts)
}

fn push_words(parts: &mut Vec<SentencePart>, words: &str) {
    let words = words.trim();
    if !words.is_empty() {
        parts.push(SentencePart {
            kind: "sentence",
            content: words.to_owned(),
            strategy: None,
            choices: None,
            fake_data_type: None,
            fixture_element: None,
        });
    }
}

fn param_of(text: &str) -> SentencePart {
    if let Some((name, member)) = text.split_once(" from ") {
        return SentencePart {
            kind: "param",
            content: name.trim().to_owned(),
            strategy: Some("fixture_element"),
            choices: None,
            fake_data_type: None,
            fixture_element: Some(member.trim().to_owned()),
        };
    }
    if let Some((name, choices)) = text.split_once(':') {
        return SentencePart {
            kind: "param",
            content: name.trim().to_owned(),
            strategy: Some("choices"),
            choices: Some(
                choices
                    .split('|')
                    .map(|choice| choice.trim().to_owned())
                    .collect(),
            ),
            fake_data_type: None,
            fixture_element: None,
        };
    }
    if let Some((name, fake_data_type)) = text.split_once('~') {
        return SentencePart {
            kind: "param",
            content: name.trim().to_owned(),
            strategy: Some("fake_data"),
            choices: None,
            fake_data_type: Some(fake_data_type.trim().replace(' ', "_"))
                .filter(|kind| !kind.is_empty()),
            fixture_element: None,
        };
    }

    SentencePart {
        kind: "param",
        content: text.trim().to_owned(),
        strategy: Some("free"),
        choices: None,
        fake_data_type: None,
        fixture_element: None,
    }
}
