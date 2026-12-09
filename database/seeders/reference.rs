use laravel::model::row;

use crate::models::{Division, FeeCategory, GradingScale, Ministry, Region, SchoolType, Series, Subsystem};

/// Référentiels camerounais : régions, départements, types d'établissement,
/// ministères, sous-systèmes, séries, barèmes et catégories de frais.
/// Chaque écriture est un `upsert` : rejouer le seeder ne crée aucun doublon.
pub async fn seed() -> laravel::Result<()> {
    Region::upsert(
        row!([
            Region {
                code: "CM-AD",
                name_fr: "Adamaoua",
                name_en: "Adamawa"
            },
            Region {
                code: "CM-CE",
                name_fr: "Centre",
                name_en: "Centre"
            },
            Region {
                code: "CM-ES",
                name_fr: "Est",
                name_en: "East"
            },
            Region {
                code: "CM-EN",
                name_fr: "Extrême-Nord",
                name_en: "Far North"
            },
            Region {
                code: "CM-LT",
                name_fr: "Littoral",
                name_en: "Littoral"
            },
            Region {
                code: "CM-NO",
                name_fr: "Nord",
                name_en: "North"
            },
            Region {
                code: "CM-NW",
                name_fr: "Nord-Ouest",
                name_en: "North West"
            },
            Region {
                code: "CM-SU",
                name_fr: "Sud",
                name_en: "South"
            },
            Region {
                code: "CM-SW",
                name_fr: "Sud-Ouest",
                name_en: "South West"
            },
            Region {
                code: "CM-OU",
                name_fr: "Ouest",
                name_en: "West"
            },
        ]),
        [Region::code],
        (Region::name_fr, Region::name_en),
    )
    .await?;

    let regions: Vec<Region> = Region::query().get().await?;
    let region_id = |code: &str| {
        regions
            .iter()
            .find(|region| region.code == code)
            .expect("région semée avant les départements")
            .id
    };

    Division::upsert(
        row!([
            Division {
                region_id: region_id("CM-CE"),
                code: "CM-CE-MFOUNDI",
                name_fr: "Mfoundi",
                name_en: "Mfoundi"
            },
            Division {
                region_id: region_id("CM-CE-NYONG"),
                code: "CM-CE-NYONG-SO",
                name_fr: "Nyong-et-So'o",
                name_en: "Nyong-et-So'o"
            },
            Division {
                region_id: region_id("CM-LT-WOURI"),
                code: "CM-LT-WOURI",
                name_fr: "Wouri",
                name_en: "Wouri"
            },
            Division {
                region_id: region_id("CM-LT-NKAM"),
                code: "CM-LT-NKAM",
                name_fr: "Nkam",
                name_en: "Nkam"
            },
            Division {
                region_id: region_id("CM-OU-MIFI"),
                code: "CM-OU-MIFI",
                name_fr: "Mifi",
                name_en: "Mifi"
            },
            Division {
                region_id: region_id("CM-OU-BAMBOUTOS"),
                code: "CM-OU-BAMBOUTOS",
                name_fr: "Bamboutos",
                name_en: "Bamboutos"
            },
            Division {
                region_id: region_id("CM-NW-MEZAM"),
                code: "CM-NW-MEZAM",
                name_fr: "Mezam",
                name_en: "Mezam"
            },
            Division {
                region_id: region_id("CM-SW-FAKO"),
                code: "CM-SW-FAKO",
                name_fr: "Fako",
                name_en: "Fako"
            },
            Division {
                region_id: region_id("CM-EN-LOGONE"),
                code: "CM-EN-LOGONE-CHAR",
                name_fr: "Logone-et-Chari",
                name_en: "Logone-et-Chari"
            },
            Division {
                region_id: region_id("CM-NO-BENOUE"),
                code: "CM-NO-BENOUE",
                name_fr: "Bénoué",
                name_en: "Benoue"
            },
            Division {
                region_id: region_id("CM-AD-VINA"),
                code: "CM-AD-VINA",
                name_fr: "Vina",
                name_en: "Vina"
            },
            Division {
                region_id: region_id("CM-ES-LOM"),
                code: "CM-ES-LOM-DJEREM",
                name_fr: "Lom-et-Djérem",
                name_en: "Lom-et-Djerem"
            },
            Division {
                region_id: region_id("CM-SU-OCEAN"),
                code: "CM-SU-OCEAN",
                name_fr: "Océan",
                name_en: "Ocean"
            },
        ]),
        [Division::code],
        (Division::name_fr, Division::name_en),
    )
    .await?;

    SchoolType::upsert(
        row!([
            SchoolType {
                code: "maternelle",
                name_fr: "Maternelle",
                name_en: "Nursery"
            },
            SchoolType {
                code: "primaire",
                name_fr: "Primaire",
                name_en: "Primary"
            },
            SchoolType {
                code: "secondaire_general",
                name_fr: "Secondaire général",
                name_en: "General secondary"
            },
            SchoolType {
                code: "secondaire_technique",
                name_fr: "Secondaire technique",
                name_en: "Technical secondary"
            },
            SchoolType {
                code: "superieur",
                name_fr: "Supérieur",
                name_en: "Higher education"
            },
            SchoolType {
                code: "cfp",
                name_fr: "Centre de formation professionnelle",
                name_en: "Vocational training centre"
            },
        ]),
        [SchoolType::code],
        (SchoolType::name_fr, SchoolType::name_en),
    )
    .await?;

    Ministry::upsert(
        row!([
            Ministry {
                code: "MINEDUB",
                name_fr: "Ministère de l'Éducation de base",
                name_en: "Ministry of Basic Education"
            },
            Ministry {
                code: "MINESEC",
                name_fr: "Ministère des Enseignements secondaires",
                name_en: "Ministry of Secondary Education"
            },
            Ministry {
                code: "MINESUP",
                name_fr: "Ministère de l'Enseignement supérieur",
                name_en: "Ministry of Higher Education"
            },
            Ministry {
                code: "MINEFOP",
                name_fr: "Ministère de la Formation professionnelle",
                name_en: "Ministry of Vocational Training"
            },
        ]),
        [Ministry::code],
        (Ministry::name_fr, Ministry::name_en),
    )
    .await?;

    Subsystem::upsert(
        row!([
            Subsystem {
                code: "fr",
                name_fr: "Francophone",
                name_en: "French-speaking"
            },
            Subsystem {
                code: "en",
                name_fr: "Anglophone",
                name_en: "English-speaking"
            },
        ]),
        [Subsystem::code],
        (Subsystem::name_fr, Subsystem::name_en),
    )
    .await?;

    let subsystems: Vec<Subsystem> = Subsystem::query().get().await?;
    let subsystem_id = |code: &str| {
        subsystems
            .iter()
            .find(|subsystem| subsystem.code == code)
            .expect("sous-système semé avant les séries")
            .id
    };

    Series::upsert(
        row!([
            Series {
                subsystem_id: subsystem_id("fr"),
                code: "fr-a",
                name_fr: "Série A — littéraire",
                name_en: "Series A — literary"
            },
            Series {
                subsystem_id: subsystem_id("fr"),
                code: "fr-c",
                name_fr: "Série C — mathématiques",
                name_en: "Series C — mathematics"
            },
            Series {
                subsystem_id: subsystem_id("fr"),
                code: "fr-d",
                name_fr: "Série D — sciences",
                name_en: "Series D — sciences"
            },
            Series {
                subsystem_id: subsystem_id("fr"),
                code: "fr-ti",
                name_fr: "Série TI — techniques industrielles",
                name_en: "Series TI — industrial techniques"
            },
            Series {
                subsystem_id: subsystem_id("en"),
                code: "en-science",
                name_fr: "Science",
                name_en: "Science"
            },
            Series {
                subsystem_id: subsystem_id("en"),
                code: "en-arts",
                name_fr: "Arts",
                name_en: "Arts"
            },
            Series {
                subsystem_id: subsystem_id("en"),
                code: "en-commercial",
                name_fr: "Commercial",
                name_en: "Commercial"
            },
        ]),
        [Series::code],
        (Series::name_fr, Series::name_en),
    )
    .await?;

    GradingScale::upsert(
        row!([
            GradingScale {
                subsystem_id: subsystem_id("fr"),
                code: "fr-20",
                name_fr: "Note sur 20",
                name_en: "Grade out of 20"
            },
            GradingScale {
                subsystem_id: subsystem_id("en"),
                code: "gce-a-u",
                name_fr: "Lettres GCE A–U",
                name_en: "GCE letters A–U"
            },
            GradingScale {
                subsystem_id: subsystem_id("en"),
                code: "gce-a-f",
                name_fr: "Lettres A–F",
                name_en: "Letters A–F"
            },
        ]),
        [GradingScale::code],
        (GradingScale::name_fr, GradingScale::name_en),
    )
    .await?;

    FeeCategory::upsert(
        row!([
            FeeCategory {
                code: "inscription",
                name_fr: "Frais d'inscription",
                name_en: "Registration fee"
            },
            FeeCategory {
                code: "scolarite",
                name_fr: "Scolarité",
                name_en: "Tuition"
            },
            FeeCategory {
                code: "tenue",
                name_fr: "Tenue scolaire",
                name_en: "School uniform"
            },
            FeeCategory {
                code: "examen",
                name_fr: "Frais d'examen",
                name_en: "Examination fee"
            },
            FeeCategory {
                code: "transport",
                name_fr: "Transport",
                name_en: "Transport"
            },
            FeeCategory {
                code: "cantine",
                name_fr: "Cantine",
                name_en: "Canteen"
            },
        ]),
        [FeeCategory::code],
        (FeeCategory::name_fr, FeeCategory::name_en),
    )
    .await?;

    Ok(())
}
