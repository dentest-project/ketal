use super::names::Names;
use serde_json::{Map, Value, json};
use uuid::Uuid;

const CONSTRAINT_KINDS: [&str; 8] = [
    "min length",
    "max length",
    "precision",
    "pattern",
    "format",
    "scale",
    "min",
    "max",
];

pub(crate) struct DomainModel<'a> {
    names: &'a Names,
    owner: Option<&'a str>,
}

impl<'a> DomainModel<'a> {
    pub(crate) fn of(names: &'a Names, owner: Option<&'a str>) -> Self {
        Self { names, owner }
    }

    pub(crate) fn properties(&self, text: &str) -> Result<Value, String> {
        entries_of(text)
            .enumerate()
            .map(|(position, entry)| self.property(position, entry))
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array)
    }

    pub(crate) fn associations(&self, text: &str) -> Result<Value, String> {
        entries_of(text)
            .enumerate()
            .map(|(position, entry)| self.association(position, entry))
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array)
    }

    pub(crate) fn property_values(&self, text: &str) -> Result<Value, String> {
        entries_of(text)
            .map(|entry| {
                let (property, value) = assignment_of(entry)?;
                let mut object = Map::new();
                object.insert(
                    "propertyId".to_owned(),
                    Value::String(
                        self.member(property)
                            .unwrap_or_else(Uuid::new_v4)
                            .to_string(),
                    ),
                );
                let (slot, value) = typed_value_of(value);
                object.insert(slot.to_owned(), value);

                Ok(Value::Object(object))
            })
            .collect::<Result<Vec<_>, String>>()
            .map(Value::Array)
    }

    pub(crate) fn association_values(&self, text: &str) -> Result<Value, String> {
        entries_of(text)
            .map(|entry| {
                let (association, target) = assignment_of(entry)?;
                Ok(json!({
                    "associationId": self.member(association).unwrap_or_else(Uuid::new_v4).to_string(),
                    "targetFixtureId": self.names.identifier_of(target)?.to_string(),
                }))
            })
            .collect::<Result<Vec<_>, String>>()
            .map(Value::Array)
    }

    fn member(&self, name: &str) -> Option<Uuid> {
        let qualified = if name.contains("'s ") {
            name.to_owned()
        } else {
            format!("{}'s {name}", self.owner?)
        };

        self.names.identifier_of(&qualified).ok()
    }

    fn property(&self, position: usize, entry: &str) -> Result<Value, String> {
        let (name, definition) = entry
            .split_once(':')
            .ok_or_else(|| format!("\"{entry}\" is not a property like \"name: string\""))?;
        let name = name.trim();
        let (kind, constraints) = match definition.split_once('(') {
            Some((kind, constraints)) => (kind.trim(), constraints.trim_end_matches(')').trim()),
            None => (definition.trim(), ""),
        };
        let nullable = kind.ends_with('?');
        let kind = kind.trim_end_matches('?');
        let constraints = constraints
            .split(',')
            .map(str::trim)
            .filter(|constraint| !constraint.is_empty())
            .map(|constraint| constraint_of(kind, constraint))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(json!({
            "id": self.member(name).map(|id| id.to_string()),
            "name": name,
            "description": "",
            "position": position,
            "type": kind,
            "nullable": nullable,
            "constraints": constraints,
        }))
    }

    fn association(&self, position: usize, entry: &str) -> Result<Value, String> {
        let malformed = || {
            format!(
                "\"{entry}\" is not an association like \"customer: one Customer as orders: many\""
            )
        };
        let (source, target) = entry.split_once(" as ").ok_or_else(malformed)?;
        let (source_name, source_side) = source.split_once(':').ok_or_else(malformed)?;
        let (target_name, target_cardinality) = target.split_once(':').ok_or_else(malformed)?;
        let (source_cardinality, target_entity) =
            source_side.trim().rsplit_once(' ').ok_or_else(malformed)?;
        let source_name = source_name.trim();

        Ok(json!({
            "id": self.member(source_name).map(|id| id.to_string()),
            "sourceName": source_name,
            "sourceCardinality": cardinality_of(source_cardinality),
            "sourcePosition": position,
            "targetEntityId": self.names.identifier_of(target_entity.trim())?.to_string(),
            "targetName": target_name.trim(),
            "targetCardinality": cardinality_of(target_cardinality),
            "targetPosition": 0,
        }))
    }
}

fn entries_of(text: &str) -> impl Iterator<Item = &str> {
    text.split(';')
        .map(str::trim)
        .filter(|entry| !entry.is_empty() && *entry != "nothing")
}

fn assignment_of(entry: &str) -> Result<(&str, &str), String> {
    entry
        .split_once('=')
        .map(|(name, value)| (name.trim(), value.trim()))
        .ok_or_else(|| format!("\"{entry}\" is not an assignment like \"name = value\""))
}

fn cardinality_of(words: &str) -> String {
    words.trim().replace(' ', "_")
}

fn constraint_of(property_type: &str, constraint: &str) -> Result<Value, String> {
    let (kind, value) = CONSTRAINT_KINDS
        .iter()
        .find_map(|kind| {
            constraint
                .strip_prefix(kind)
                .and_then(|rest| rest.strip_prefix(' '))
                .map(|value| (*kind, value.trim()))
        })
        .ok_or_else(|| format!("\"{constraint}\" is not a known constraint"))?;
    let slot = match kind {
        "format" => return Ok(json!({ "kind": kind, "format": value.replace(' ', "_") })),
        "pattern" => "stringValue",
        "min length" | "max length" | "precision" | "scale" => "integerValue",
        _ => match property_type {
            "integer" => "integerValue",
            "decimal" => "decimalValue",
            _ => "stringValue",
        },
    };
    let value = if slot == "integerValue" {
        value
            .parse::<i64>()
            .map(Value::from)
            .map_err(|error| format!("\"{value}\" is not a number: {error}"))?
    } else {
        Value::String(value.to_owned())
    };

    Ok(json!({ "kind": kind.replace(' ', "_"), slot: value }))
}

fn typed_value_of(value: &str) -> (&'static str, Value) {
    if let Some(text) = value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
    {
        return ("stringValue", Value::String(text.to_owned()));
    }
    match value {
        "yes" => return ("booleanValue", Value::Bool(true)),
        "no" => return ("booleanValue", Value::Bool(false)),
        _ => {}
    }
    if let Ok(number) = value.parse::<i64>() {
        return ("integerValue", Value::from(number));
    }
    let unsigned = value.strip_prefix('-').unwrap_or(value);
    let is_decimal = unsigned.split_once('.').is_some_and(|(whole, fraction)| {
        [whole, fraction].iter().all(|part| {
            !part.is_empty() && part.chars().all(|character| character.is_ascii_digit())
        })
    });
    if is_decimal {
        return ("decimalValue", Value::String(value.to_owned()));
    }

    ("stringValue", Value::String(value.to_owned()))
}

pub(crate) fn snake_cased(value: Value) -> Value {
    match value {
        Value::Object(object) => Value::Object(
            object
                .into_iter()
                .map(|(key, value)| (snake_case(&key), snake_cased(value)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(snake_cased).collect()),
        other => other,
    }
}

fn snake_case(key: &str) -> String {
    let mut snake = String::new();
    for character in key.chars() {
        if character.is_uppercase() {
            snake.push('_');
        }
        snake.extend(character.to_lowercase());
    }

    snake
}
