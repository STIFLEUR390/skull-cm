use laravel::db::Transaction;

/// La procédure bancaire est versionnée : une modification insère une nouvelle
/// version, la précédente reste consultable pour l'historique.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("school_payment_procedures", |table| {
            table.id();
            table.foreign_id("school_id").constrained().cascade_on_delete();
            table.integer("version").default(1);
            table.boolean("bank_payments_enabled").default(false);
            table.string("bank_name").nullable();
            table.string("bank_account_name").nullable();
            table.string("bank_account_number").nullable();
            table.json("steps");
            table.integer("validation_days").default(1);
            table.string("bordereau_template").nullable();
            table.big_integer("cash_ceiling").default(0);
            table.string("cashier_name").nullable();
            table.timestamps();
            table.unique(["school_id", "version"]);
        })
        .await
}
