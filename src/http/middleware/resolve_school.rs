use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::models::{Membership, MembershipStatus, School, User};
use crate::support::tenant;

/// Résout l'établissement du chemin et vérifie que l'utilisateur y a accès.
/// Un non-membre obtient un 404 : l'existence de l'établissement ne fuit pas.
#[middleware]
pub async fn resolve_school(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let school: School = request.model("school").await?;

    let Some(user) = auth.user().await? else {
        return laravel::abort(401);
    };

    if !user.is_super_admin {
        let membership = Membership::query()
            .filter(Membership::user_id.eq(user.id as i64))
            .filter(Membership::school_id.eq(school.id))
            .first()
            .await?;

        match membership {
            Some(membership) if membership.status == MembershipStatus::Active => {}
            Some(_) => return laravel::abort(403),
            None => return laravel::abort(404),
        }
    }

    tenant::set_current_school(school.id);

    Ok(next.run(request).await)
}
