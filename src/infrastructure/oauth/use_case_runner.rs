use jsonrpc_usecase::{JsonRpcService, RequestHeaders};
use serde_json::{Map, Value, json};

const INVALID_PARAMS: i64 = -32602;

#[derive(Clone)]
pub(super) struct UseCaseRunner {
    service: JsonRpcService,
}

#[derive(Debug)]
pub(super) enum UseCaseFailure {
    InvalidParams,
    Refused(i64),
    Unanswered,
}

impl UseCaseRunner {
    pub(super) fn new(service: JsonRpcService) -> Self {
        Self { service }
    }

    pub(super) async fn run(
        &self,
        use_case: &str,
        params: Map<String, Value>,
    ) -> Result<Value, UseCaseFailure> {
        let call = json!({ "jsonrpc": "2.0", "id": 1, "method": use_case, "params": params });
        let response = self
            .service
            .handle_value_with_headers(call, RequestHeaders::new(Vec::<(String, String)>::new()))
            .await
            .ok_or(UseCaseFailure::Unanswered)?;

        match (response.get("result"), response.pointer("/error/code")) {
            (Some(answer), None) => Ok(answer.clone()),
            (_, Some(code)) => match code.as_i64() {
                Some(INVALID_PARAMS) => Err(UseCaseFailure::InvalidParams),
                Some(code) => Err(UseCaseFailure::Refused(code)),
                None => Err(UseCaseFailure::Unanswered),
            },
            _ => Err(UseCaseFailure::Unanswered),
        }
    }
}

pub(super) fn params<'a>(
    values: impl IntoIterator<Item = (&'a str, Option<Value>)>,
) -> Map<String, Value> {
    values
        .into_iter()
        .filter_map(|(name, value)| value.map(|value| (name.to_owned(), value)))
        .collect()
}
