use super::entities::assistant_scope::AssistantScope;

const USE_CASES_KEPT_FROM_DELEGATES: [&str; 18] = [
    "Register",
    "Login",
    "RequestPasswordReset",
    "ResetPassword",
    "CloseMyAccount",
    "UpdateMyPersonalInformation",
    "RegisterAssistant",
    "RequestAssistantAuthorization",
    "ShowAssistantAuthorizationRequest",
    "ApproveAssistantAuthorizationRequest",
    "DenyAssistantAuthorizationRequest",
    "ExchangeAssistantAuthorizationCode",
    "RefreshAssistantTokens",
    "ListMyAssistants",
    "DisconnectAssistant",
    "CreateAccessToken",
    "ListMyAccessTokens",
    "RevokeAccessToken",
];
const READING_PREFIXES: [&str; 6] = ["Show", "List", "Search", "Pull", "Reveal", "WhoAmI"];

pub fn is_kept_from_delegates(use_case: &str) -> bool {
    USE_CASES_KEPT_FROM_DELEGATES.contains(&use_case)
}

pub fn only_reads(use_case: &str) -> bool {
    READING_PREFIXES
        .iter()
        .any(|prefix| use_case.starts_with(prefix))
}

pub fn grants(scopes: &[AssistantScope], use_case: &str) -> bool {
    scopes.contains(&AssistantScope::Write)
        || (only_reads(use_case) && scopes.contains(&AssistantScope::Read))
}
