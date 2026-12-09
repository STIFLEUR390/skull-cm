use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("schools", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.foreign_id("school_type_id").constrained();
            table.foreign_id("ministry_id").constrained();
            table.foreign_id("subsystem_id").constrained();
            table.foreign_id("region_id").constrained();
            table.foreign_id("division_id").constrained();
            table.string("arrondissement");
            table.string("authorization_number").nullable();
            table.string("address").nullable();
            table.string("phone").nullable();
            table.string("email").nullable();
            table.string("logo_path").nullable();
            table.string("active_school_year").nullable();
            table.string("default_locale").default("fr");
            table.string("currency").default("XAF");
            table.string("timezone").default("Africa/Douala");
            table.string("primary_color").default("#0f766e");
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
