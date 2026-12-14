use super::assistant::Assistant;
use crate::infrastructure::auth::AccessTokenGate;
use jsonrpc_usecase::{__private::UseCaseRegistration, RequestHeaders};
use serde_json::{Map, Value, json};

pub(crate) const ACTOR_HEADER: &str = "x-acting-user";
pub(crate) const ANSWERED: &str = "answered";

const AUTHORIZATION_HEADER: &str = "authorization";

const ACCESS_DENIED: i64 = -32001;

#[derive(Debug)]
pub(crate) struct UseCaseCall {
    use_case: String,
    arguments: Option<Map<String, Value>>,
    actor: Option<String>,
    access_token: Option<String>,
    outcome: Option<Outcome>,
}

#[derive(Debug)]
enum Outcome {
    Answer(Value),
    Failure {
        code: i64,
        message: String,
        data: Value,
    },
}

impl Outcome {
    fn of(response: &Value) -> Result<Self, String> {
        match (response.get("result"), response.get("error")) {
            (Some(answer), None) => Ok(Self::Answer(answer.clone())),
            (None, Some(error)) => Ok(Self::failed(error)),
            _ => Err(format!("Unexpected response: {response}")),
        }
    }

    fn failed(error: &Value) -> Self {
        Self::Failure {
            code: error
                .get("code")
                .and_then(Value::as_i64)
                .unwrap_or_default(),
            message: error
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            data: error.get("data").cloned().unwrap_or(Value::Null),
        }
    }
}

impl UseCaseCall {
    pub(crate) fn of(action: &str) -> Result<Self, String> {
        let use_case = use_case_named(action);
        let exists = jsonrpc_usecase::__private::inventory::iter::<UseCaseRegistration>()
            .any(|registration| registration.method == use_case);

        if !exists {
            return Err(format!(
                "No use case matches \"{action}\" (looked for {use_case})"
            ));
        }

        Ok(Self {
            use_case,
            arguments: None,
            actor: None,
            access_token: None,
            outcome: None,
        })
    }

    pub(crate) fn use_case(&self) -> &str {
        &self.use_case
    }

    pub(crate) fn with_arguments(mut self, arguments: Map<String, Value>) -> Self {
        self.arguments = Some(arguments);
        self
    }

    pub(crate) fn by(mut self, actor: Option<String>) -> Self {
        self.actor = actor;
        self
    }

    pub(crate) fn carrying(mut self, access_token: &str) -> Self {
        self.access_token = Some(access_token.to_owned());
        self
    }

    pub(crate) async fn call(mut self, service: &AccessTokenGate) -> Result<Self, String> {
        let mut request = json!({ "jsonrpc": "2.0", "id": 1, "method": self.use_case });
        if let (Some(arguments), Some(request)) = (&self.arguments, request.as_object_mut()) {
            request.insert("params".to_owned(), Value::Object(arguments.clone()));
        }
        let headers = RequestHeaders::new(
            self.actor
                .iter()
                .map(|actor| (ACTOR_HEADER.to_owned(), actor.clone()))
                .chain(self.access_token.as_deref().map(carried)),
        );
        let response = service
            .handle_value_with_headers(request, headers)
            .await
            .ok_or("The use case did not answer")?;

        self.outcome = Some(Outcome::of(&response)?);

        Ok(self)
    }

    pub(crate) async fn ask(mut self, assistant: &mut Assistant) -> Result<Self, String> {
        let result = assistant
            .use_tool(
                self.actor.as_deref(),
                &self.use_case,
                self.arguments.clone().unwrap_or_default(),
            )
            .await?;
        let told = result
            .content
            .first()
            .and_then(|content| content.as_text())
            .ok_or_else(|| format!("{} told nothing to the assistant", self.use_case))?;
        let told: Value = serde_json::from_str(&told.text).map_err(|error| {
            format!(
                "{} told the assistant {}: {error}",
                self.use_case, told.text
            )
        })?;

        self.outcome = Some(if result.is_error == Some(true) {
            Outcome::failed(&told)
        } else {
            Outcome::Answer(told)
        });

        Ok(self)
    }

    pub(crate) async fn attempt(self, assistant: &mut Assistant) -> Result<Self, String> {
        assistant
            .try_tool(
                self.actor.as_deref(),
                &self.use_case,
                self.arguments.clone().unwrap_or_default(),
            )
            .await?;

        Ok(self)
    }

    pub(crate) fn answer(&self) -> Result<&Value, String> {
        match &self.outcome {
            Some(Outcome::Answer(answer)) => Ok(answer),
            Some(Outcome::Failure { message, .. }) => {
                Err(format!("{} failed: {message}", self.use_case))
            }
            None => Err(format!("{} was not called", self.use_case)),
        }
    }

    pub(crate) fn failure_details(&self) -> Result<&Value, String> {
        match &self.outcome {
            Some(Outcome::Failure { data, .. }) => Ok(data),
            Some(Outcome::Answer(answer)) => {
                Err(format!("{} succeeded with {answer}", self.use_case))
            }
            None => Err(format!("{} was not called", self.use_case)),
        }
    }

    pub(crate) fn ensure_failed_because(&self, reason: &str) -> Result<(), String> {
        match &self.outcome {
            Some(Outcome::Failure { message, .. }) => {
                if meaning_of(&words_of(message)) == meaning_of(reason) {
                    Ok(())
                } else {
                    Err(format!(
                        "{} failed because {}",
                        self.use_case,
                        words_of(message)
                    ))
                }
            }
            Some(Outcome::Answer(answer)) => {
                Err(format!("{} succeeded with {answer}", self.use_case))
            }
            None => Err(format!("{} was not called", self.use_case)),
        }
    }

    pub(crate) fn was_denied_access(&self) -> bool {
        matches!(&self.outcome, Some(Outcome::Failure { code, .. }) if *code == ACCESS_DENIED)
    }
}

pub(crate) fn carried(access_token: &str) -> (String, String) {
    (
        AUTHORIZATION_HEADER.to_owned(),
        format!("Bearer {access_token}"),
    )
}

pub(crate) async fn call_together(
    service: &AccessTokenGate,
    access_token: &str,
    actions: &[String],
) -> Result<Vec<(String, String)>, String> {
    let calls = actions
        .iter()
        .enumerate()
        .map(|(position, action)| {
            let call = UseCaseCall::of(action)?;

            Ok(json!({ "jsonrpc": "2.0", "id": position, "method": call.use_case() }))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let responses = service
        .handle_value_with_headers(
            Value::Array(calls),
            RequestHeaders::new([carried(access_token)]),
        )
        .await
        .ok_or("The use cases did not answer")?;
    let responses = responses
        .as_array()
        .filter(|responses| responses.len() == actions.len())
        .ok_or_else(|| format!("Unexpected response: {responses}"))?;

    actions
        .iter()
        .zip(responses)
        .enumerate()
        .map(|(position, (action, response))| {
            if response.get("id").and_then(Value::as_u64) != u64::try_from(position).ok() {
                return Err(format!("Unexpected response to {action}: {response}"));
            }
            let ending = match Outcome::of(response)? {
                Outcome::Answer(_) => ANSWERED.to_owned(),
                Outcome::Failure { message, .. } => words_of(&message),
            };

            Ok((action.clone(), ending))
        })
        .collect()
}

pub(crate) fn use_case_named(action: &str) -> String {
    action
        .split_whitespace()
        .filter(|word| !matches!(word.to_lowercase().as_str(), "a" | "an" | "the"))
        .map(capitalized)
        .collect()
}

fn capitalized(word: &str) -> String {
    let mut characters = word.chars();

    characters
        .next()
        .map(|first| first.to_uppercase().chain(characters).collect())
        .unwrap_or_default()
}

pub(crate) fn words_of(message: &str) -> String {
    let mut words = String::new();
    for character in message.chars() {
        if character.is_uppercase() && !words.is_empty() {
            words.push(' ');
        }
        words.extend(character.to_lowercase());
    }

    words
}

pub(crate) fn meaning_of(reason: &str) -> Vec<String> {
    let reason = format!(" {} ", reason.to_lowercase())
        .replace(" does not exist ", " not found ")
        .replace(" do not exist ", " not found ")
        .replace(" cannot ", " can not ");
    let mut words: Vec<String> = reason
        .split_whitespace()
        .filter(|word| {
            !matches!(
                *word,
                "a" | "an"
                    | "the"
                    | "i"
                    | "they"
                    | "am"
                    | "is"
                    | "are"
                    | "to"
                    | "of"
                    | "my"
                    | "this"
                    | "that"
                    | "be"
                    | "user"
            )
        })
        .map(|word| match word.strip_suffix('s') {
            Some(singular) if !singular.ends_with('s') => singular.to_owned(),
            _ => word.to_owned(),
        })
        .collect();
    words.sort();

    words
}
