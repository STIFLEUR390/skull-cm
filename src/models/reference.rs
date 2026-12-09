use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::support::i18n::Locale;

/// Référentiels stables du produit. Ils sont alimentés par les seeders, jamais
/// écrits à la main dans un handler.
#[model]
pub struct Region {
    pub id: i64,
    pub code: String,
    pub name_fr: String,
    pub name_en: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Region {
    pub fn label(&self, locale: Locale) -> &str {
        match locale {
            Locale::Fr => &self.name_fr,
            Locale::En => &self.name_en,
        }
    }
}

#[model]
pub struct Division {
    pub id: i64,
    pub region_id: i64,
    pub code: String,
    pub name_fr: String,
    pub name_en: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub region: BelongsTo<Region>,
}

impl Division {
    pub fn label(&self, locale: Locale) -> &str {
        match locale {
            Locale::Fr => &self.name_fr,
            Locale::En => &self.name_en,
        }
    }
}

#[model]
pub struct SchoolType {
    pub id: i64,
    pub code: String,
    pub name_fr: String,
    pub name_en: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl SchoolType {
    pub fn label(&self, locale: Locale) -> &str {
        match locale {
            Locale::Fr => &self.name_fr,
            Locale::En => &self.name_en,
        }
    }
}

#[model]
pub struct Ministry {
    pub id: i64,
    pub code: String,
    pub name_fr: String,
    pub name_en: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Ministry {
    pub fn label(&self, locale: Locale) -> &str {
        match locale {
            Locale::Fr => &self.name_fr,
            Locale::En => &self.name_en,
        }
    }
}

#[model]
pub struct Subsystem {
    pub id: i64,
    pub code: String,
    pub name_fr: String,
    pub name_en: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Subsystem {
    pub fn label(&self, locale: Locale) -> &str {
        match locale {
            Locale::Fr => &self.name_fr,
            Locale::En => &self.name_en,
        }
    }
}

#[model]
pub struct Series {
    pub id: i64,
    pub subsystem_id: i64,
    pub code: String,
    pub name_fr: String,
    pub name_en: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub subsystem: BelongsTo<Subsystem>,
}

impl Series {
    pub fn label(&self, locale: Locale) -> &str {
        match locale {
            Locale::Fr => &self.name_fr,
            Locale::En => &self.name_en,
        }
    }
}

#[model]
pub struct GradingScale {
    pub id: i64,
    pub subsystem_id: i64,
    pub code: String,
    pub name_fr: String,
    pub name_en: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub subsystem: BelongsTo<Subsystem>,
}

impl GradingScale {
    pub fn label(&self, locale: Locale) -> &str {
        match locale {
            Locale::Fr => &self.name_fr,
            Locale::En => &self.name_en,
        }
    }
}

#[model]
pub struct FeeCategory {
    pub id: i64,
    pub code: String,
    pub name_fr: String,
    pub name_en: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl FeeCategory {
    pub fn label(&self, locale: Locale) -> &str {
        match locale {
            Locale::Fr => &self.name_fr,
            Locale::En => &self.name_en,
        }
    }
}
