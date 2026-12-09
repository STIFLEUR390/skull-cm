use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, HasMany, model};
use laravel::prelude::*;

use crate::models::{
    Division, Membership, MembershipStatus, Ministry, Region, SchoolPaymentProcedure, SchoolType,
    Subsystem, User,
};
use crate::support::i18n::Locale;

#[model]
pub struct School {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub school_type_id: i64,
    pub ministry_id: i64,
    pub subsystem_id: i64,
    pub region_id: i64,
    pub division_id: i64,
    pub arrondissement: String,
    pub authorization_number: Option<String>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub logo_path: Option<String>,
    pub active_school_year: Option<String>,
    pub default_locale: Locale,
    pub currency: String,
    pub timezone: String,
    pub primary_color: String,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub school_type: BelongsTo<SchoolType>,
    #[belongs_to]
    pub ministry: BelongsTo<Ministry>,
    #[belongs_to]
    pub subsystem: BelongsTo<Subsystem>,
    #[belongs_to]
    pub region: BelongsTo<Region>,
    #[belongs_to]
    pub division: BelongsTo<Division>,
    #[has_many]
    pub memberships: HasMany<Membership>,
    #[has_many]
    pub payment_procedures: HasMany<SchoolPaymentProcedure>,
}

pub struct SchoolPolicy;

impl SchoolPolicy {
    /// Un super-admin voit tout ; un membre actif ne voit que son établissement.
    async fn member(user: &User, school_id: i64) -> laravel::Result<Option<Membership>> {
        Membership::query()
            .filter(Membership::user_id.eq(user.id as i64))
            .filter(Membership::school_id.eq(school_id))
            .filter(Membership::status.eq(MembershipStatus::Active))
            .first()
            .await
    }
}

#[policy]
impl SchoolPolicy {
    pub async fn view_any(user: &User) -> bool {
        user.is_super_admin
    }

    pub async fn create(user: &User) -> bool {
        user.is_super_admin
    }

    pub async fn view(user: &User, school: &School) -> laravel::Result<Access> {
        if user.is_super_admin || Self::member(user, school.id).await?.is_some() {
            Ok(Access::allow())
        } else {
            Ok(Access::deny_as_not_found())
        }
    }

    pub async fn update(user: &User, school: &School) -> laravel::Result<Access> {
        let administers = match Self::member(user, school.id).await? {
            Some(membership) => membership.role.administers_school(),
            None => false,
        };

        if user.is_super_admin || administers {
            Ok(Access::allow())
        } else {
            Ok(Access::deny_as_not_found())
        }
    }

    pub async fn delete(user: &User, _school: &School) -> bool {
        user.is_super_admin
    }

    pub async fn manage_members(user: &User, school: &School) -> laravel::Result<Access> {
        Self::update(user, school).await
    }

    pub async fn manage_finance(user: &User, school: &School) -> laravel::Result<Access> {
        let manages = match Self::member(user, school.id).await? {
            Some(membership) => membership.role.manages_finance(),
            None => false,
        };

        if user.is_super_admin || manages {
            Ok(Access::allow())
        } else {
            Ok(Access::deny_as_not_found())
        }
    }
}
