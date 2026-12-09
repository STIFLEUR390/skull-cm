use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{
    Division, Membership, MembershipStatus, Ministry, Region, School, SchoolPaymentProcedure, SchoolPolicy, SchoolType,
    Subsystem,
};
use crate::support::i18n::Locale;

const DEFAULT_COLOR: &str = "#0f766e";

#[laravel::input(fills = School)]
#[validate(authorize(SchoolPolicy::create))]
pub struct StoreSchool {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, max_length(80), alpha_dash, unique(School::slug))]
    #[transform(lowercase)]
    slug: String,
    #[validate(required, exists(SchoolType::id))]
    school_type_id: i64,
    #[validate(required, exists(Ministry::id))]
    ministry_id: i64,
    #[validate(required, exists(Subsystem::id))]
    subsystem_id: i64,
    #[validate(required, exists(Region::id))]
    region_id: i64,
    #[validate(required, exists(Division::id))]
    division_id: i64,
    #[validate(required, max_length(255))]
    arrondissement: String,
    #[validate(max_length(255))]
    authorization_number: Option<String>,
    #[validate(max_length(255))]
    address: Option<String>,
    #[validate(max_length(40))]
    phone: Option<String>,
    #[validate(email, max_length(255))]
    email: Option<String>,
    #[validate(max_length(20))]
    active_school_year: Option<String>,
    default_locale: Locale,
    is_active: bool,
}

#[laravel::input(fills = School)]
#[validate(authorize(SchoolPolicy::update, route("school")))]
pub struct UpdateSchool {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, max_length(80), alpha_dash, unique(School::slug, ignore = route("school")))]
    #[transform(lowercase)]
    slug: String,
    #[validate(required, exists(SchoolType::id))]
    school_type_id: i64,
    #[validate(required, exists(Ministry::id))]
    ministry_id: i64,
    #[validate(required, exists(Subsystem::id))]
    subsystem_id: i64,
    #[validate(required, exists(Region::id))]
    region_id: i64,
    #[validate(required, exists(Division::id))]
    division_id: i64,
    #[validate(required, max_length(255))]
    arrondissement: String,
    #[validate(max_length(255))]
    authorization_number: Option<String>,
    #[validate(max_length(255))]
    address: Option<String>,
    #[validate(max_length(40))]
    phone: Option<String>,
    #[validate(email, max_length(255))]
    email: Option<String>,
    #[validate(max_length(20))]
    active_school_year: Option<String>,
    default_locale: Locale,
    is_active: bool,
}

/// Données de référence partagées par les formulaires d'établissement.
async fn references() -> laravel::Result<serde_json::Value> {
    let school_types = SchoolType::query().order_by(SchoolType::name_fr).get().await?;
    let ministries = Ministry::query().order_by(Ministry::name_fr).get().await?;
    let subsystems = Subsystem::query().order_by(Subsystem::name_fr).get().await?;
    let regions = Region::query().order_by(Region::name_fr).get().await?;
    let divisions = Division::query().order_by(Division::name_fr).get().await?;

    Ok(serde_json::json!({
        "schoolTypes": school_types,
        "ministries": ministries,
        "subsystems": subsystems,
        "regions": regions,
        "divisions": divisions,
        "locales": Locale::ALL,
    }))
}

pub async fn index(auth: Auth<crate::models::User>) -> laravel::Result<Page> {
    let user = auth.user().await?.or_abort(401)?;
    user.authorize(SchoolPolicy::view_any, ()).await?;

    let schools = School::query()
        .with((School::school_type, School::region, School::subsystem))
        .order_by(School::name)
        .get()
        .await?;

    Ok(inertia::render("Schools/Index", props! { schools }))
}

pub async fn dashboard(auth: Auth<crate::models::User>) -> laravel::Result<Page> {
    let user = auth.user().await?.or_abort(401)?;

    let schools = if user.is_super_admin {
        School::query()
            .with((School::school_type, School::region))
            .order_by(School::name)
            .get()
            .await?
    } else {
        let ids: Vec<i64> = Membership::query()
            .filter(Membership::user_id.eq(user.id))
            .filter(Membership::status.eq(MembershipStatus::Active))
            .get()
            .await?
            .iter()
            .map(|membership| membership.school_id)
            .collect();

        School::query()
            .with((School::school_type, School::region))
            .filter(School::id.is_in(&ids))
            .order_by(School::name)
            .get()
            .await?
    };

    Ok(inertia::render(
        "Dashboard",
        props! { schools, isSuperAdmin => user.is_super_admin },
    ))
}

pub async fn create(auth: Auth<crate::models::User>) -> laravel::Result<Page> {
    let user = auth.user().await?.or_abort(401)?;
    user.authorize(SchoolPolicy::create, ()).await?;

    Ok(inertia::render(
        "Schools/Form",
        props! {
            school => serde_json::Value::Null,
            references => references().await?,
            defaults => serde_json::json!({ "color": DEFAULT_COLOR }),
        },
    ))
}

pub async fn store(Valid(form): Valid<StoreSchool>) -> laravel::Result<Redirect> {
    let school = create!(School { ..form }).await?;

    Ok(redirect!(show, school.id))
}

pub async fn show(school: School) -> laravel::Result<Page> {
    let school = School::query()
        .with((
            School::school_type,
            School::ministry,
            School::subsystem,
            School::region,
            School::division,
        ))
        .find_or_fail(school.id)
        .await?;

    let procedure = SchoolPaymentProcedure::query()
        .filter(SchoolPaymentProcedure::school_id.eq(school.id))
        .order_by(SchoolPaymentProcedure::version.desc())
        .first()
        .await?;

    let memberships = Membership::query()
        .filter(Membership::school_id.eq(school.id))
        .with(Membership::user)
        .order_by(Membership::role)
        .get()
        .await?;

    Ok(inertia::render(
        "Schools/Show",
        props! { school, procedure, memberships },
    ))
}

pub async fn edit(school: School) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Schools/Form",
        props! { school, references => references().await? },
    ))
}

pub async fn update(school: School, Valid(form): Valid<UpdateSchool>) -> laravel::Result<Redirect> {
    let mut school = school;

    update!(school { ..form }).await?;

    Ok(redirect!(show, school.id))
}

pub async fn destroy(auth: Auth<crate::models::User>, school: School) -> laravel::Result<Redirect> {
    let user = auth.user().await?.or_abort(401)?;
    user.authorize(SchoolPolicy::delete, &school).await?;

    school.delete().await?;

    Ok(Redirect::to("/admin/schools"))
}
