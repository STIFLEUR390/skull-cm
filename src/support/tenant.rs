use laravel::context;

use crate::models::School;

const CURRENT_SCHOOL: &str = "school.current_id";

/// Mémorise l'établissement résolu pour la requête courante. Le contexte est
/// propre à chaque requête ; aucun scope global implicite n'existe.
pub fn set_current_school(id: i64) {
    context::add(CURRENT_SCHOOL, id);
}

pub fn current_school_id() -> Option<i64> {
    context::get(CURRENT_SCHOOL)
}

/// Établissement de la requête, relu depuis la base. Les handlers filtrent
/// ensuite explicitement chaque requête métier sur son `id`.
pub async fn current_school() -> laravel::Result<Option<School>> {
    let Some(id) = current_school_id() else {
        return Ok(None);
    };

    School::query().find(id).await
}

pub async fn require_current_school() -> laravel::Result<School> {
    match current_school().await? {
        Some(school) => Ok(school),
        None => laravel::abort!(404),
    }
}
