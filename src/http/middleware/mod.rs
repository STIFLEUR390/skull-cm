mod handle_inertia_requests;
mod locale;
mod school_context;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use locale::resolve_locale;
pub use school_context::resolve_school;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
