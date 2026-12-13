use serde_json::{Value, json};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SentencePart {
    pub(crate) kind: &'static str,
    pub(crate) content: String,
    pub(crate) strategy: Option<&'static str>,
    pub(crate) choices: Option<Vec<String>>,
    pub(crate) fake_data_type: Option<String>,
}

impl SentencePart {
    pub(crate) fn as_json(&self, id: Option<String>) -> Value {
        json!({
            "id": id,
            "type": self.kind,
            "content": self.content,
            "strategy": self.strategy,
            "choices": self.choices,
            "fakeDataType": self.fake_data_type,
        })
    }
}

pub(crate) fn template_of(text: &str) -> Value {
    Value::Array(
        text.split(',')
            .map(param_of)
            .map(|column| match column.fake_data_type.as_deref() {
                Some("row_index") => json!({ "header": column.content, "strategy": "row_index" }),
                _ => json!({
                    "header": column.content,
                    "strategy": column.strategy,
                    "choices": column.choices,
                    "fakeDataType": column.fake_data_type,
                }),
            })
            .collect(),
    )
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
        });
    }
}

fn param_of(text: &str) -> SentencePart {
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
        };
    }

    SentencePart {
        kind: "param",
        content: text.trim().to_owned(),
        strategy: Some("free"),
        choices: None,
        fake_data_type: None,
    }
}
