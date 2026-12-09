use laravel::model::{BelongsTo, model};
use laravel::prelude::*;

use crate::models::School;

/// Une ligne par version de la procédure de paiement. Le parent consulte
/// toujours la version la plus récente (`version` maximale).
#[model]
pub struct SchoolPaymentProcedure {
    pub id: i64,
    pub school_id: i64,
    pub version: i32,
    pub bank_payments_enabled: bool,
    pub bank_name: Option<String>,
    pub bank_account_name: Option<String>,
    pub bank_account_number: Option<String>,
    pub steps: serde_json::Value,
    pub validation_days: i32,
    pub bordereau_template: Option<String>,
    pub cash_ceiling: i64,
    pub cashier_name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub school: BelongsTo<School>,
}

impl SchoolPaymentProcedure {
    pub fn steps(&self) -> Vec<String> {
        serde_json::from_value(self.steps.clone()).unwrap_or_default()
    }

    /// Une procédure bancaire n'est utilisable que si la banque, le compte et
    /// les étapes sont renseignés.
    pub fn bank_ready(&self) -> bool {
        self.bank_name.as_ref().is_some_and(|v| !v.trim().is_empty())
            && self
                .bank_account_number
                .as_ref()
                .is_some_and(|v| !v.trim().is_empty())
            && !self.steps().is_empty()
    }
}
