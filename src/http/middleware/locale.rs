use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::models::User;
use crate::support::i18n::{self, Locale};

/// Applique la langue de l'utilisateur : session d'abord, puis préférence
/// enregistrée sur le compte, puis langue de l'établissement, puis français.
#[middleware]
pub async fn resolve_locale(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(session) = request.session().ok() else {
        i18n::set_current(Locale::default());
        return Ok(next.run(request).await);
    };

    let chosen = session
        .get::<String>("locale")
        .and_then(|code| Locale::from_code(&code));

    let user = auth.user().await?;

    let locale = i18n::resolve(chosen.or(user.as_ref().and_then(|user| user.locale)), None);

    i18n::set_current(locale);

    Ok(next.run(request).await)
}
