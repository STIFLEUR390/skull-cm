use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Membership, MembershipPolicy, MembershipRole, MembershipStatus, School, SchoolPolicy, User};
use crate::support::tenant;

#[laravel::input]
#[validate(authorize(SchoolPolicy::manage_members, route("school")))]
pub struct StoreMembership {
    #[validate(required, email, exists(User::email))]
    email: String,
    #[validate(
        required,
        one_of(
            "director",
            "censor",
            "discipline_master",
            "bursar",
            "cashier",
            "department_head",
            "teacher",
            "librarian",
            "parent",
            "student"
        )
    )]
    role: MembershipRole,
}

#[laravel::input]
#[validate(authorize(MembershipPolicy::update, route("membership")))]
pub struct UpdateMembership {
    #[validate(
        required,
        one_of(
            "director",
            "censor",
            "discipline_master",
            "bursar",
            "cashier",
            "department_head",
            "teacher",
            "librarian",
            "parent",
            "student"
        )
    )]
    role: MembershipRole,
    #[validate(required, one_of("invited", "active", "suspended"))]
    status: MembershipStatus,
}

pub async fn index(school: School) -> laravel::Result<Page> {
    let school = current(&school).await?;

    let memberships = Membership::query()
        .filter(Membership::school_id.eq(school.id))
        .with(Membership::user)
        .order_by(Membership::role)
        .get()
        .await?;

    Ok(inertia::render("Schools/Members", props! { school, memberships }))
}

pub async fn store(school: School, Valid(form): Valid<StoreMembership>) -> laravel::Result<Redirect> {
    let school = current(&school).await?;

    let Some(user) = User::query().filter(User::email.eq(&form.email)).first().await? else {
        invalid!(email => "Aucun compte ne correspond à cet email.");
    };

    let existing = Membership::query()
        .filter(Membership::user_id.eq(user.id))
        .filter(Membership::school_id.eq(school.id))
        .exists()
        .await?;

    if existing {
        invalid!(email => "Cette personne appartient déjà à l'établissement.");
    }

    create!(Membership {
        user_id: user.id,
        school_id: school.id,
        role: form.role,
        status: MembershipStatus::Active,
    })
    .await?;

    Ok(back(&school))
}

pub async fn update(
    school: School,
    membership: Membership,
    Valid(form): Valid<UpdateMembership>,
) -> laravel::Result<Redirect> {
    let school = current(&school).await?;
    let mut membership = owned(&school, membership)?;

    update!(membership {
        role: form.role,
        status: form.status
    })
    .await?;

    Ok(back(&school))
}

pub async fn destroy(auth: Auth<User>, school: School, membership: Membership) -> laravel::Result<Redirect> {
    let user = auth.user().await?.or_abort(401)?;
    let school = current(&school).await?;
    let membership = owned(&school, membership)?;

    user.authorize(MembershipPolicy::delete, &membership).await?;
    membership.delete().await?;

    Ok(back(&school))
}

async fn current(school: &School) -> laravel::Result<School> {
    let current = tenant::require_current_school().await?;

    if current.id != school.id {
        laravel::abort!(404);
    }

    Ok(current)
}

/// Une appartenance d'une autre école ne doit jamais être modifiable depuis
/// l'URL d'une école : elle est traitée comme inexistante.
fn owned(school: &School, membership: Membership) -> laravel::Result<Membership> {
    if membership.school_id != school.id {
        laravel::abort!(404);
    }

    Ok(membership)
}

fn back(school: &School) -> Redirect {
    Redirect::to(format!("/schools/{}/members", school.id))
}
