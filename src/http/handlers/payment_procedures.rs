use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{School, SchoolPaymentProcedure, SchoolPolicy};
use crate::support::tenant;

#[laravel::input]
#[validate(authorize(SchoolPolicy::manage_finance, route("school")))]
pub struct StorePaymentProcedure {
    bank_payments_enabled: bool,
    #[validate(max_length(255))]
    bank_name: Option<String>,
    #[validate(max_length(255))]
    bank_account_name: Option<String>,
    #[validate(max_length(255))]
    bank_account_number: Option<String>,
    #[validate(required, max_items(10), each(string, max_length(255)))]
    steps: Vec<String>,
    #[validate(required, between(0, 30))]
    validation_days: i32,
    #[validate(max_length(255))]
    bordereau_template: Option<String>,
    #[validate(required, min_value(0))]
    cash_ceiling: i64,
    #[validate(max_length(255))]
    cashier_name: Option<String>,
}

pub async fn show(_school: School) -> laravel::Result<Page> {
    let school = tenant::require_current_school().await?;

    let history = SchoolPaymentProcedure::query()
        .filter(SchoolPaymentProcedure::school_id.eq(school.id))
        .order_by(SchoolPaymentProcedure::version.desc())
        .get()
        .await?;

    let current = history.first().cloned();

    Ok(inertia::render(
        "Payments/Procedure",
        props! { school, current, history },
    ))
}

pub async fn store(_school: School, Valid(form): Valid<StorePaymentProcedure>) -> laravel::Result<Redirect> {
    let school = tenant::require_current_school().await?;

    let filled = |value: &Option<String>| value.as_ref().is_some_and(|value| !value.trim().is_empty());

    if form.bank_payments_enabled {
        if !filled(&form.bank_name) {
            invalid!(bank_name => "Indiquez la banque qui reçoit les versements.");
        }
        if !filled(&form.bank_account_number) {
            invalid!(bank_account_number => "Indiquez le numéro de compte à créditer.");
        }
        if form.steps.is_empty() {
            invalid!(steps => "Décrivez au moins une étape du paiement à la banque.");
        }
    }

    let next_version = SchoolPaymentProcedure::query()
        .filter(SchoolPaymentProcedure::school_id.eq(school.id))
        .order_by(SchoolPaymentProcedure::version.desc())
        .first()
        .await?
        .map_or(1, |procedure| procedure.version + 1);

    create!(SchoolPaymentProcedure {
        school_id: school.id,
        version: next_version,
        bank_payments_enabled: form.bank_payments_enabled,
        bank_name: form.bank_name,
        bank_account_name: form.bank_account_name,
        bank_account_number: form.bank_account_number,
        steps: serde_json::json!(form.steps),
        validation_days: form.validation_days,
        bordereau_template: form.bordereau_template,
        cash_ceiling: form.cash_ceiling,
        cashier_name: form.cashier_name,
    })
    .await?;

    Ok(Redirect::to(format!("/schools/{}/payments", school.id)))
}
