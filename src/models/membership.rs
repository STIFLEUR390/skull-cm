use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::{School, User};
use crate::support::i18n::Locale;

/// Rôle porté par une appartenance à un établissement. Un même utilisateur peut
/// avoir des rôles différents dans plusieurs établissements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MembershipRole {
    SuperAdmin,
    Director,
    Censor,
    DisciplineMaster,
    Bursar,
    Cashier,
    DepartmentHead,
    Teacher,
    Librarian,
    Parent,
    Student,
}

impl MembershipRole {
    pub const ALL: [MembershipRole; 11] = [
        MembershipRole::SuperAdmin,
        MembershipRole::Director,
        MembershipRole::Censor,
        MembershipRole::DisciplineMaster,
        MembershipRole::Bursar,
        MembershipRole::Cashier,
        MembershipRole::DepartmentHead,
        MembershipRole::Teacher,
        MembershipRole::Librarian,
        MembershipRole::Parent,
        MembershipRole::Student,
    ];

    pub fn translation_key(self) -> &'static str {
        match self {
            MembershipRole::SuperAdmin => "role.super_admin",
            MembershipRole::Director => "role.director",
            MembershipRole::Censor => "role.censor",
            MembershipRole::DisciplineMaster => "role.discipline_master",
            MembershipRole::Bursar => "role.bursar",
            MembershipRole::Cashier => "role.cashier",
            MembershipRole::DepartmentHead => "role.department_head",
            MembershipRole::Teacher => "role.teacher",
            MembershipRole::Librarian => "role.librarian",
            MembershipRole::Parent => "role.parent",
            MembershipRole::Student => "role.student",
        }
    }

    pub fn label(self, locale: Locale) -> &'static str {
        crate::support::i18n::translate(locale, self.translation_key())
    }

    /// Rôles qui administrent l'établissement et ses membres.
    pub fn administers_school(self) -> bool {
        matches!(
            self,
            MembershipRole::SuperAdmin | MembershipRole::Director
        )
    }

    /// Rôles qui peuvent paramétrer la caisse et la procédure bancaire.
    pub fn manages_finance(self) -> bool {
        matches!(
            self,
            MembershipRole::SuperAdmin
                | MembershipRole::Director
                | MembershipRole::Bursar
                | MembershipRole::Cashier
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MembershipStatus {
    Active,
    Inactive,
}

#[model]
pub struct Membership {
    pub id: i64,
    pub user_id: i64,
    pub school_id: i64,
    pub role: MembershipRole,
    pub status: MembershipStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub school: BelongsTo<School>,
}

impl Membership {
    pub fn is_active(&self) -> bool {
        self.status == MembershipStatus::Active
    }
}

pub struct MembershipPolicy;

impl MembershipPolicy {
    async fn administers(user: &User, school_id: i64) -> laravel::Result<bool> {
        if user.is_super_admin {
            return Ok(true);
        }

        let membership = Membership::query()
            .filter(Membership::user_id.eq(user.id as i64))
            .filter(Membership::school_id.eq(school_id))
            .filter(Membership::status.eq(MembershipStatus::Active))
            .first()
            .await?;

        Ok(membership.is_some_and(|membership| membership.role.administers_school()))
    }
}

#[policy]
impl MembershipPolicy {
    pub async fn update(user: &User, membership: &Membership) -> laravel::Result<Access> {
        if Self::administers(user, membership.school_id).await? {
            Ok(Access::allow())
        } else {
            Ok(Access::deny_as_not_found())
        }
    }

    pub async fn delete(user: &User, membership: &Membership) -> laravel::Result<Access> {
        Self::update(user, membership).await
    }
}
