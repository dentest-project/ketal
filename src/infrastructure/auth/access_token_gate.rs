use super::access_token_access::AccessTokenAccess;
use crate::business::RequestContext;
use jsonrpc_usecase::{Error, JsonRpcService, RequestHeaders};
use serde_json::{Value, json};

#[derive(Clone)]
pub struct AccessTokenGate {
    service: JsonRpcService,
    access: AccessTokenAccess,
}

enum Verdict {
    Allowed(Value),
    Refused(Option<Value>),
}

impl AccessTokenGate {
    pub fn new(service: JsonRpcService, access: AccessTokenAccess) -> Self {
        Self { service, access }
    }

    pub fn endpoint(&self) -> &str {
        self.service.endpoint()
    }

    pub async fn handle_json_with_headers(
        &self,
        body: &str,
        headers: RequestHeaders,
    ) -> Option<String> {
        match serde_json::from_str::<Value>(body) {
            Ok(request) => self
                .handle_value_with_headers(request, headers)
                .await
                .map(|response| response.to_string()),
            Err(_) => self.service.handle_json_with_headers(body, headers).await,
        }
    }

    pub async fn handle_value_with_headers(
        &self,
        request: Value,
        headers: RequestHeaders,
    ) -> Option<Value> {
        let Some(context) = self.access.context_granted_through(&headers).await else {
            return self
                .service
                .handle_value_with_headers(request, headers)
                .await;
        };

        match request {
            Value::Array(calls) if !calls.is_empty() => {
                let mut responses = Vec::new();
                for call in calls {
                    responses.extend(self.handle_call(call, &context, &headers).await);
                }

                (!responses.is_empty()).then_some(Value::Array(responses))
            }
            call => self.handle_call(call, &context, &headers).await,
        }
    }

    async fn handle_call(
        &self,
        call: Value,
        context: &RequestContext,
        headers: &RequestHeaders,
    ) -> Option<Value> {
        match verdict_on(call, context) {
            Verdict::Allowed(call) => {
                self.service
                    .handle_value_with_headers(call, headers.clone())
                    .await
            }
            Verdict::Refused(response) => response,
        }
    }
}

fn verdict_on(call: Value, context: &RequestContext) -> Verdict {
    let refusal = call
        .get("method")
        .and_then(Value::as_str)
        .and_then(|method| context.ensure_can_call(method).err());

    match refusal {
        Some(refusal) => Verdict::Refused(call.get("id").map(|id| {
            json!({
                "jsonrpc": "2.0",
                "error": {
                    "code": refusal.code(),
                    "message": refusal.message(),
                    "data": refusal.data(),
                },
                "id": id,
            })
        })),
        None => Verdict::Allowed(call),
    }
}
