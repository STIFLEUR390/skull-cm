use laravel::auth::Auth;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::models::User;
use crate::support::i18n::Locale;

#[laravel::input]
#[validate(authenticated)]
pub struct SetLocale {
    locale: Locale,
}

/// Enregistre le choix de langue pour la session et, si un compte est
/// connecté, comme préférence persistante.
pub async fn store(auth: Auth<User>, input: ValidRequest<SetLocale>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();

    if let Ok(session) = request.session() {
        session.put("locale", form.locale.code());
    }

    if let Some(mut user) = auth.user().await? {
        update!(user {
            locale: Some(form.locale)
        })
        .await?;
    }

    Ok(Redirect::back())
}
