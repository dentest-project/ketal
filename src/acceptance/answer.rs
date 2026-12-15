use super::{names::Names, placeholder::placeholder_in_words};
use serde_json::Value;

pub(crate) struct Answer<'a> {
    value: &'a Value,
    names: &'a Names,
}

impl<'a> Answer<'a> {
    pub(crate) fn new(value: &'a Value, names: &'a Names) -> Self {
        Self { value, names }
    }

    pub(crate) fn ensure_contains(&self, rows: &[Vec<String>]) -> Result<(), String> {
        for row in rows {
            let [field, expected] = row.as_slice() else {
                return Err(format!("Expected a field and a value, got {row:?}"));
            };
            self.ensure_field_is(self.value, field, expected)?;
        }

        Ok(())
    }

    pub(crate) fn ensure_lists_within(
        &self,
        field: &str,
        rows: &[Vec<String>],
    ) -> Result<(), String> {
        Answer::new(&field_of(self.value, field)?, self.names).ensure_lists(rows)
    }

    pub(crate) fn ensure_lists(&self, rows: &[Vec<String>]) -> Result<(), String> {
        let items = self
            .value
            .as_array()
            .ok_or_else(|| format!("The answer is not a list: {}", self.value))?;
        let Some((fields, expected_items)) = rows.split_first() else {
            return Err("The table needs a first row naming the fields".to_owned());
        };

        if items.len() != expected_items.len() {
            return Err(format!(
                "Expected {} items, got {}: {}",
                expected_items.len(),
                items.len(),
                self.value
            ));
        }
        for (item, expected_item) in items.iter().zip(expected_items) {
            for (field, expected) in fields.iter().zip(expected_item) {
                self.ensure_field_is(item, field, expected)?;
            }
        }

        Ok(())
    }

    pub(crate) fn ensure_listed_item_reads(
        &self,
        key: &str,
        identifier: &str,
        field: &str,
        expected: &str,
    ) -> Result<(), String> {
        let items = self
            .value
            .as_array()
            .ok_or_else(|| format!("The answer is not a list: {}", self.value))?;
        let item = items
            .iter()
            .find(|item| field_of(item, key).is_ok_and(|value| self.in_words(&value) == identifier))
            .ok_or_else(|| format!("No listed item has the {key} \"{identifier}\""))?;
        let actual = field_of(item, field)?;
        let actual = actual.as_str().unwrap_or_default();

        if actual == expected {
            Ok(())
        } else {
            Err(format!(
                "Expected the {field} to read:\n{expected}\n---\ngot:\n{actual}\n---"
            ))
        }
    }

    pub(crate) fn ensure_reads(&self, field: &str, expected: &str) -> Result<(), String> {
        let actual = field_of(self.value, field)?;
        let actual = actual.as_str().unwrap_or_default();

        if actual == expected {
            Ok(())
        } else {
            Err(format!(
                "Expected the {field} to read:\n{expected}\n---\ngot:\n{actual}\n---"
            ))
        }
    }

    pub(crate) fn ensure_lists_nothing(&self) -> Result<(), String> {
        match self.value {
            Value::Array(items) if items.is_empty() => Ok(()),
            _ => Err(format!("Expected nothing, got {}", self.value)),
        }
    }

    fn ensure_field_is(&self, value: &Value, field: &str, expected: &str) -> Result<(), String> {
        let actual = self.in_words(&field_of(value, field)?);

        if actual == expected {
            Ok(())
        } else {
            Err(format!(
                "Expected {field} to be \"{expected}\", got \"{actual}\""
            ))
        }
    }

    fn in_words(&self, value: &Value) -> String {
        match value {
            Value::Null => "nothing".to_owned(),
            Value::Bool(true) => "yes".to_owned(),
            Value::Bool(false) => "no".to_owned(),
            Value::Number(number) => number.to_string(),
            Value::String(text) => self
                .names
                .name_of(text)
                .map(str::to_owned)
                .or_else(|| placeholder_in_words(text))
                .unwrap_or_else(|| enumerated_in_words(text)),
            Value::Array(items) if items.is_empty() => "nothing".to_owned(),
            Value::Array(items) => items
                .iter()
                .map(|item| self.in_words(item))
                .collect::<Vec<_>>()
                .join(", "),
            Value::Object(object) => ["name", "title", "username", "content", "sourceName"]
                .iter()
                .find_map(|field| object.get(*field))
                .or_else(|| object.get("id"))
                .map(|value| self.in_words(value))
                .unwrap_or_else(|| value.to_string()),
        }
    }
}

fn field_of(value: &Value, field: &str) -> Result<Value, String> {
    field
        .split("'s ")
        .flat_map(|part| part.split("' "))
        .try_fold(value.clone(), |value, field| {
            nested(&value, &camel_case(field))
        })
}

fn nested(value: &Value, key: &str) -> Result<Value, String> {
    match value {
        Value::Array(items) => items
            .iter()
            .map(|item| nested(item, key))
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array),
        Value::Null => Ok(Value::Null),
        _ => value
            .get(key)
            .cloned()
            .ok_or_else(|| format!("The answer has no {key}: {value}")),
    }
}

pub(crate) fn camel_case(words: &str) -> String {
    words
        .split_whitespace()
        .enumerate()
        .map(|(position, word)| {
            let word = word.to_lowercase();
            let mut characters = word.chars();
            match (position, characters.next()) {
                (0, _) => word.clone(),
                (_, Some(first)) => first.to_uppercase().chain(characters).collect(),
                (_, None) => String::new(),
            }
        })
        .collect()
}

fn enumerated_in_words(text: &str) -> String {
    let is_enumerated = !text.is_empty()
        && text
            .chars()
            .all(|character| character.is_ascii_lowercase() || character == '_');

    if is_enumerated {
        text.replace('_', " ")
    } else {
        text.to_owned()
    }
}
