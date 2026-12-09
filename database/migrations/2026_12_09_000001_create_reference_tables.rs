use laravel::db::Transaction;

/// Référentiels camerounais : régions, divisions, types d'établissement, ministères,
/// sous-systèmes, séries, barèmes et catégories de frais. Les seules données de
/// référence du produit vivent ici, jamais en dur dans les handlers.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("regions", |table| {
            table.id();
            table.string("code").unique();
            table.string("name_fr");
            table.string("name_en");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("divisions", |table| {
            table.id();
            table.foreign_id("region_id").constrained().cascade_on_delete();
            table.string("code").unique();
            table.string("name_fr");
            table.string("name_en");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("school_types", |table| {
            table.id();
            table.string("code").unique();
            table.string("name_fr");
            table.string("name_en");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("ministries", |table| {
            table.id();
            table.string("code").unique();
            table.string("name_fr");
            table.string("name_en");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("subsystems", |table| {
            table.id();
            table.string("code").unique();
            table.string("name_fr");
            table.string("name_en");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("series", |table| {
            table.id();
            table.foreign_id("subsystem_id").constrained().cascade_on_delete();
            table.string("code").unique();
            table.string("name_fr");
            table.string("name_en");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("grading_scales", |table| {
            table.id();
            table.foreign_id("subsystem_id").constrained().cascade_on_delete();
            table.string("code").unique();
            table.string("name_fr");
            table.string("name_en");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("fee_categories", |table| {
            table.id();
            table.string("code").unique();
            table.string("name_fr");
            table.string("name_en");
            table.timestamps();
        })
        .await
}
