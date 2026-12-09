use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::models::{Membership, MembershipStatus, School, User};
use crate::support::tenant;

/// Résout l'établissement du chemin et vérifie que l'utilisateur y a accès.
/// Un non-membre obtient un 404 : l'existence de l'établissement ne fuit pas.
#[middleware]
pub async fn resolve_school(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let school: School = request.model("school").await?;

    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };

    if !user.is_super_admin {
        let membership = Membership::query()
            .filter(Membership::user_id.eq(user.id))
            .filter(Membership::school_id.eq(school.id))
            .first()
            .await?;

        match membership {
            Some(membership) if membership.status == MembershipStatus::Active => {}
            Some(_) => laravel::abort!(403),
            None => laravel::abort!(404),
        }
    }

    tenant::set_current_school(school.id);

    Ok(next.run(request).await)
}
