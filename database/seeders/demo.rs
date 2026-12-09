use laravel::model::create;

use crate::models::{
    Division, Membership, MembershipRole, MembershipStatus, Ministry, Region, School, SchoolPaymentProcedure,
    SchoolType, Subsystem, User,
};

/// Jeu de démonstration : un super-admin Skull, un directeur, un établissement
/// et sa procédure de paiement. Rejouable sans créer de doublon.
pub async fn seed() -> laravel::Result<()> {
    let region = Region::query()
        .filter(Region::code.eq("CM-CE"))
        .first()
        .await?
        .expect("référentiel des régions semé");
    let division = Division::query()
        .filter(Division::code.eq("CM-CE-MFOUNDI"))
        .first()
        .await?
        .expect("référentiel des départements semé");
    let school_type = SchoolType::query()
        .filter(SchoolType::code.eq("secondaire_general"))
        .first()
        .await?
        .expect("référentiel des types d'établissement semé");
    let ministry = Ministry::query()
        .filter(Ministry::code.eq("MINESEC"))
        .first()
        .await?
        .expect("référentiel des ministères semé");
    let subsystem = Subsystem::query()
        .filter(Subsystem::code.eq("fr"))
        .first()
        .await?
        .expect("référentiel des sous-systèmes semé");

    let super_admin = User::update_or_create(
        User::email.eq("admin@skull.test"),
        create!(User {
            name: "Super Admin Skull",
            password: "password",
            is_super_admin: true,
            ..
        }),
    )
    .await?;

    let director = User::update_or_create(
        User::email.eq("directeur@skull.test"),
        create!(User {
            name: "Directeur Démo",
            password: "password",
            ..
        }),
    )
    .await?;

    let school = School::update_or_create(
        School::slug.eq("lycee-demo"),
        create!(School {
            name: "Lycée de démonstration",
            region_id: region.id,
            division_id: division.id,
            school_type_id: school_type.id,
            ministry_id: ministry.id,
            subsystem_id: subsystem.id,
            arrondissement: "Yaoundé III",
            authorization_number: Some("0001/MINESEC/DEMO".to_string()),
            address: Some("Quartier Mballa II, Yaoundé".to_string()),
            phone: Some("+237 6 99 00 00 00".to_string()),
            email: Some("contact@lycee-demo.cm".to_string()),
            active_school_year: Some("2026-2027".to_string()),
            ..
        }),
    )
    .await?;

    for (user, role) in [
        (&super_admin, MembershipRole::Director),
        (&director, MembershipRole::Director),
    ] {
        let existing = Membership::query()
            .filter(Membership::user_id.eq(user.id))
            .filter(Membership::school_id.eq(school.id))
            .first()
            .await?;

        if existing.is_none() {
            create!(Membership {
                user_id: user.id,
                school_id: school.id,
                role,
                status: MembershipStatus::Active,
            })
            .await?;
        }
    }

    let has_procedure = SchoolPaymentProcedure::query()
        .filter(SchoolPaymentProcedure::school_id.eq(school.id))
        .exists()
        .await?;

    if !has_procedure {
        create!(SchoolPaymentProcedure {
            school_id: school.id,
            version: 1,
            bank_payments_enabled: false,
            bank_name: None::<String>,
            bank_account_name: None::<String>,
            bank_account_number: None::<String>,
            bordereau_template: None::<String>,
            steps: serde_json::json!([
                "Se présenter à la caisse de l'établissement avec le matricule de l'élève",
                "Payer en espèces le montant indiqué sur l'avis de versement",
                "Recevoir le reçu numéroté remis par le caissier",
            ]),
            validation_days: 1,
            cash_ceiling: 250_000,
            cashier_name: Some("Caisse principale".to_string()),
        })
        .await?;
    }

    Ok(())
}
