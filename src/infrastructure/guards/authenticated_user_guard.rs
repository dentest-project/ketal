use crate::business::RequestContext;
use jsonrpc_usecase::{Guard, GuardContext};

#[derive(Default)]
pub struct AuthenticatedUserGuard;

impl Guard for AuthenticatedUserGuard {
    fn can_proceed(&self, context: &GuardContext) -> bool {
        context
            .get_context::<RequestContext>()
            .is_some_and(|request_context| {
                request_context.user.is_some()
                    && request_context
                        .ensure_can_call(context.request().method())
                        .is_ok()
            })
    }
}
