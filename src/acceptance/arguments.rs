use super::{
    answer::camel_case,
    domain_model::DomainModel,
    names::Names,
    placeholder::placeholder,
    sentence::{parts_of, template_of},
};
use serde_json::{Map, Value};

const SPECIFICATION: &str = include_str!("../../openrpc.json");

pub(crate) struct Arguments<'a> {
    specification: Value,
    use_case: &'a str,
    names: &'a Names,
}

impl<'a> Arguments<'a> {
    pub(crate) fn of(use_case: &'a str, names: &'a Names) -> Result<Self, String> {
        let specification = serde_json::from_str(SPECIFICATION)
            .map_err(|error| format!("The specification is unreadable: {error}"))?;

        Ok(Self {
            specification,
            use_case,
            names,
        })
    }

    pub(crate) fn read(&self, rows: &[Vec<String>]) -> Result<Map<String, Value>, String> {
        let parameters = self.parameters()?;
        let mut arguments = Map::new();
        let owner = rows.iter().find_map(|row| match row.as_slice() {
            [argument, value] if argument == "domain entity" || argument == "entity" => {
                Some(value.as_str())
            }
            _ => None,
        });
        let domain_model = DomainModel::of(self.names, owner);

        for row in rows {
            let [argument, value] = row.as_slice() else {
                return Err(format!("Expected an argument and a value, got {row:?}"));
            };
            let special = match argument.as_str() {
                "sentence" => Some(("parts", self.parts_of(value)?)),
                "properties" => Some(("properties", domain_model.properties(value)?)),
                "associations" => Some(("associations", domain_model.associations(value)?)),
                "property values" => Some(("propertyValues", domain_model.property_values(value)?)),
                "association values" => {
                    Some(("associationValues", domain_model.association_values(value)?))
                }
                "examples" => Some(("examples", examples_of(value)?)),
                "table" => Some(("content", table_of(value))),
                "placeholder" => Some(("content", Value::String(placeholder(value)))),
                "table template" => Some(("extraParamTemplate", template_of(value, self.names)?)),
                "fixture cells" => Some(("fixtureCells", self.fixture_cells_of(value)?)),
                "assistant" => Some((
                    "clientId",
                    Value::String(self.names.identifier_of(value)?.to_string()),
                )),
                _ => None,
            };
            if let Some((name, value)) = special {
                arguments.insert(name.to_owned(), value);
                continue;
            }
            let name = camel_case(argument);
            let identifier_name = format!("{name}Id");
            let identifiers_name = format!("{}Ids", name.trim_end_matches('s'));
            let (name, schema) = [name, identifier_name, identifiers_name]
                .into_iter()
                .find_map(|name| {
                    let schema = parameters.iter().find_map(|parameter| {
                        (parameter.get("name")?.as_str()? == name).then(|| parameter.get("schema"))
                    })??;
                    Some((name, schema))
                })
                .ok_or_else(|| format!("{} takes no {argument}", self.use_case))?;
            arguments.insert(name, self.value_of(value, schema)?);
        }

        Ok(arguments)
    }

    fn parts_of(&self, sentence: &str) -> Result<Value, String> {
        parts_of(sentence)?
            .iter()
            .map(|part| {
                let id = self
                    .names
                    .identifier_of(&part.content)
                    .ok()
                    .map(|id| id.to_string());
                part.as_json(id, self.names)
            })
            .collect::<Result<Vec<_>, String>>()
            .map(Value::Array)
    }

    fn fixture_cells_of(&self, text: &str) -> Result<Value, String> {
        text.split(';')
            .map(str::trim)
            .filter(|cell| !cell.is_empty() && *cell != "nothing")
            .map(|cell| {
                let malformed = || format!("\"{cell}\" should read fixture at row 1 column 0");
                let (fixture, place) = cell.split_once(" at row ").ok_or_else(malformed)?;
                let (row, column) = place.split_once(" column ").ok_or_else(malformed)?;
                let mut fixture_cell = Map::new();
                fixture_cell.insert(
                    "row".to_owned(),
                    Value::from(row.trim().parse::<u64>().map_err(|_| malformed())?),
                );
                fixture_cell.insert(
                    "column".to_owned(),
                    Value::from(column.trim().parse::<u64>().map_err(|_| malformed())?),
                );
                fixture_cell.insert(
                    "fixtureId".to_owned(),
                    Value::String(self.names.identifier_of(fixture.trim())?.to_string()),
                );

                Ok(Value::Object(fixture_cell))
            })
            .collect::<Result<Vec<_>, String>>()
            .map(Value::Array)
    }

    fn parameters(&self) -> Result<&Vec<Value>, String> {
        self.specification
            .get("methods")
            .and_then(Value::as_array)
            .and_then(|methods| {
                methods.iter().find(|method| {
                    method.get("name").and_then(Value::as_str) == Some(self.use_case)
                })
            })
            .and_then(|method| method.get("params"))
            .and_then(Value::as_array)
            .ok_or_else(|| format!("{} is not specified", self.use_case))
    }

    fn value_of(&self, value: &str, schema: &Value) -> Result<Value, String> {
        let schema = self.resolved(schema)?;

        if let Some(alternatives) = schema
            .get("anyOf")
            .or_else(|| schema.get("oneOf"))
            .and_then(Value::as_array)
        {
            if value == "nothing" {
                return Ok(Value::Null);
            }
            let alternative = alternatives
                .iter()
                .find(|alternative| alternative.get("type").and_then(Value::as_str) != Some("null"))
                .ok_or("No usable alternative")?;
            return self.value_of(value, alternative);
        }
        if let Some(choices) = schema.get("enum").and_then(Value::as_array) {
            let wanted = value.to_lowercase().replace(' ', "_");
            return choices
                .iter()
                .find(|choice| choice.as_str() == Some(wanted.as_str()))
                .cloned()
                .ok_or_else(|| format!("\"{value}\" is not one of {choices:?}"));
        }

        match schema.get("type").and_then(Value::as_str) {
            Some("array") => {
                let items = schema
                    .get("items")
                    .ok_or("A list needs its items described")?;
                value
                    .replace(" and ", ", ")
                    .split(',')
                    .map(str::trim)
                    .filter(|item| !item.is_empty() && *item != "nothing")
                    .map(|item| self.value_of(item, items))
                    .collect::<Result<Vec<_>, _>>()
                    .map(Value::Array)
            }
            Some("boolean") => Ok(Value::Bool(matches!(value, "yes" | "true"))),
            Some("integer") => value
                .parse::<i64>()
                .map(Value::from)
                .map_err(|error| format!("\"{value}\" is not a number: {error}")),
            _ if schema.get("format").and_then(Value::as_str) == Some("uuid") => {
                Ok(Value::String(self.names.identifier_of(value)?.to_string()))
            }
            _ if value == "nothing" => Ok(Value::String(String::new())),
            _ => Ok(Value::String(value.to_owned())),
        }
    }

    fn resolved<'s>(&'s self, schema: &'s Value) -> Result<&'s Value, String> {
        match schema.get("$ref").and_then(Value::as_str) {
            Some(reference) => {
                let pointer = reference.trim_start_matches('#');
                self.specification
                    .pointer(pointer)
                    .ok_or_else(|| format!("{reference} is not specified"))
            }
            None => Ok(schema),
        }
    }
}

fn examples_of(text: &str) -> Result<Value, String> {
    text.split(';')
        .map(str::trim)
        .filter(|example| !example.is_empty())
        .map(|example| {
            let (name, values) = example
                .split_once(':')
                .ok_or_else(|| format!("\"{example}\" should read name: values"))?;
            let values: Vec<Value> = values
                .split(',')
                .map(|value| Value::String(value.trim().to_owned()))
                .collect();
            let mut example = Map::new();
            example.insert("name".to_owned(), Value::String(name.trim().to_owned()));
            example.insert("values".to_owned(), Value::Array(values));

            Ok(Value::Object(example))
        })
        .collect::<Result<Vec<_>, String>>()
        .map(Value::Array)
}

fn table_of(text: &str) -> Value {
    Value::Array(
        text.split(';')
            .map(|row| {
                Value::Array(
                    row.split(',')
                        .map(|cell| Value::String(cell.trim().to_owned()))
                        .collect(),
                )
            })
            .collect(),
    )
}
