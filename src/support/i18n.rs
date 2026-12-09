use std::collections::BTreeMap;

use laravel::{context, prelude::*};
use serde::{Deserialize, Serialize};

/// Langues de l'application. Le français est la langue par défaut, l'anglais la
/// seconde ; `Bilingual` décrit un établissement, pas une langue d'affichage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Locale {
    Fr,
    En,
}

impl Locale {
    pub const ALL: [Locale; 2] = [Locale::Fr, Locale::En];

    pub fn code(self) -> &'static str {
        match self {
            Locale::Fr => "fr",
            Locale::En => "en",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "fr" => Some(Locale::Fr),
            "en" => Some(Locale::En),
            _ => None,
        }
    }

    /// Libellé de la langue, toujours écrit dans cette langue.
    pub fn label(self) -> &'static str {
        match self {
            Locale::Fr => "Français",
            Locale::En => "English",
        }
    }
}

impl Default for Locale {
    fn default() -> Self {
        Locale::Fr
    }
}

/// Table de traduction : clé, texte français, texte anglais. Une page est finie
/// quand ses clés existent ici dans les deux langues.
const MESSAGES: &[(&str, &str, &str)] = &[
    ("app.name", "Skull", "Skull"),
    ("app.tagline", "Gestion d'établissements scolaires", "School management"),
    ("nav.schools", "Établissements", "Schools"),
    ("nav.members", "Membres", "Members"),
    ("nav.payments", "Paiements", "Payments"),
    ("nav.logout", "Déconnexion", "Log out"),
    ("nav.login", "Connexion", "Log in"),
    ("common.save", "Enregistrer", "Save"),
    ("common.cancel", "Annuler", "Cancel"),
    ("common.create", "Créer", "Create"),
    ("common.edit", "Modifier", "Edit"),
    ("common.delete", "Supprimer", "Delete"),
    ("common.back", "Retour", "Back"),
    ("common.actions", "Actions", "Actions"),
    ("common.status", "Statut", "Status"),
    ("common.active", "Actif", "Active"),
    ("common.inactive", "Inactif", "Inactive"),
    ("common.language", "Langue", "Language"),
    ("common.theme", "Thème", "Theme"),
    ("common.light", "Clair", "Light"),
    ("common.dark", "Sombre", "Dark"),
    ("common.system", "Système", "System"),
    ("common.loading", "Chargement…", "Loading…"),
    ("common.none", "Aucun", "None"),
    (
        "common.required",
        "Ce champ est obligatoire.",
        "This field is required.",
    ),
    ("schools.title", "Établissements", "Schools"),
    ("schools.create", "Nouvel établissement", "New school"),
    ("schools.edit", "Modifier l'établissement", "Edit school"),
    ("schools.name", "Nom", "Name"),
    ("schools.slug", "Identifiant", "Slug"),
    ("schools.type", "Type", "Type"),
    ("schools.ministry", "Ministère de tutelle", "Supervising ministry"),
    ("schools.subsystem", "Sous-système", "Subsystem"),
    ("schools.region", "Région", "Region"),
    ("schools.division", "Division", "Division"),
    ("schools.arrondissement", "Arrondissement", "Subdivision"),
    ("schools.authorization", "Numéro d'agrément", "Authorization number"),
    ("schools.address", "Adresse", "Address"),
    ("schools.phone", "Téléphone", "Phone"),
    ("schools.email", "Email", "Email"),
    ("schools.school_year", "Année scolaire active", "Active school year"),
    ("schools.default_locale", "Langue par défaut", "Default language"),
    ("schools.primary_color", "Couleur de l'établissement", "School color"),
    ("schools.empty", "Aucun établissement pour le moment.", "No school yet."),
    ("schools.created", "Établissement créé.", "School created."),
    ("schools.updated", "Établissement mis à jour.", "School updated."),
    ("schools.deleted", "Établissement supprimé.", "School deleted."),
    ("members.title", "Membres", "Members"),
    ("members.add", "Ajouter un membre", "Add member"),
    ("members.name", "Nom", "Name"),
    ("members.email", "Email", "Email"),
    ("members.role", "Rôle", "Role"),
    ("members.role_changed", "Rôle modifié.", "Role changed."),
    ("members.added", "Membre ajouté.", "Member added."),
    ("members.removed", "Membre retiré.", "Member removed."),
    ("members.inactive", "Ce membre est inactif.", "This member is inactive."),
    ("role.super_admin", "Super-admin Skull", "Skull super admin"),
    ("role.director", "Directeur / Proviseur", "Principal"),
    ("role.censor", "Censeur", "Vice principal"),
    ("role.discipline_master", "Surveillant général", "Discipline master"),
    ("role.bursar", "Intendant / Économe", "Bursar"),
    ("role.cashier", "Comptable-caissier", "Accountant / Cashier"),
    ("role.department_head", "Chef de département", "Department head"),
    ("role.teacher", "Enseignant", "Teacher"),
    ("role.librarian", "Bibliothécaire", "Librarian"),
    ("role.parent", "Parent", "Parent"),
    ("role.student", "Élève", "Student"),
    ("payments.title", "Procédure de paiement", "Payment procedure"),
    ("payments.bank", "Paiement bancaire", "Bank payment"),
    ("payments.enabled", "Paiement bancaire activé", "Bank payment enabled"),
    ("payments.bank_name", "Banque", "Bank"),
    ("payments.account_name", "Libellé du compte", "Account name"),
    ("payments.account_number", "Numéro de compte", "Account number"),
    ("payments.steps", "Étapes", "Steps"),
    (
        "payments.validation_days",
        "Délai de validation (jours)",
        "Validation delay (days)",
    ),
    ("payments.bordereau", "Modèle de bordereau", "Deposit slip template"),
    ("payments.cash_ceiling", "Plafond espèces (FCFA)", "Cash ceiling (XAF)"),
    ("payments.cashier", "Responsable de caisse", "Cashier"),
    ("payments.saved", "Procédure enregistrée.", "Procedure saved."),
    (
        "payments.requires_details",
        "Renseignez la banque, le compte et les étapes avant d'activer le paiement bancaire.",
        "Fill in the bank, account and steps before enabling bank payment.",
    ),
    ("payments.version", "Version", "Version"),
    ("files.title", "Fichiers", "Files"),
    ("files.photo", "Photo", "Photo"),
    ("files.document", "Pièce justificative", "Supporting document"),
    ("files.receipt", "Reçu ou bulletin", "Receipt or report card"),
    ("files.upload", "Téléverser", "Upload"),
    ("errors.forbidden", "Action non autorisée.", "Action not allowed."),
    ("errors.not_found", "Ressource introuvable.", "Resource not found."),
    ("dashboard.title", "Tableau de bord", "Dashboard"),
    ("dashboard.welcome", "Bonjour", "Hello"),
    ("dashboard.my_schools", "Mes établissements", "My schools"),
    ("schools.list", "Établissements", "Schools"),
    ("schools.view", "Consulter", "View"),
    ("schools.is_active", "Établissement actif", "Active school"),
    ("schools.count", "établissement(s)", "school(s)"),
    ("members.status", "Statut", "Status"),
    ("members.invited", "Invité", "Invited"),
    ("members.suspended", "Suspendu", "Suspended"),
    ("payments.title", "Procédure de paiement", "Payment procedure"),
    ("payments.history", "Historique des versions", "Version history"),
    (
        "payments.cash_only",
        "Paiement à la caisse uniquement",
        "Cash payment only",
    ),
    ("payments.settings", "Paramètres de la procédure", "Procedure settings"),
    (
        "payments.cash_help",
        "Montant maximal accepté en espèces à la caisse.",
        "Maximum amount accepted in cash at the cash desk.",
    ),
    (
        "payments.steps_help",
        "Une étape par ligne, dans l'ordre.",
        "One step per line, in order.",
    ),
    ("files.uploaded", "Fichier téléversé.", "File uploaded."),
    ("common.yes", "Oui", "Yes"),
    ("common.no", "Non", "No"),
    ("common.remove", "Retirer", "Remove"),
    ("members.invite", "Inviter", "Invite"),
    (
        "members.empty",
        "Aucun membre rattaché à cet établissement.",
        "No member is attached to this school.",
    ),
    ("members.activate", "Réactiver", "Reactivate"),
    ("members.suspend", "Suspendre", "Suspend"),
    ("payments.procedure", "Procédure de paiement", "Payment procedure"),
    ("payments.manage", "Gérer la procédure", "Manage procedure"),
    (
        "payments.no_procedure",
        "Aucune procédure publiée.",
        "No procedure published.",
    ),
    ("payments.add_step", "Ajouter une étape", "Add a step"),
    (
        "payments.step_placeholder",
        "Ex. : Retirer un bordereau à la caisse",
        "E.g.: Collect a payment slip at the cashier",
    ),
    (
        "payments.steps_hint",
        "Décrivez la procédure de l'établissement, étape par étape.",
        "Describe the school procedure, step by step.",
    ),
    (
        "payments.publish",
        "Publier une nouvelle version",
        "Publish a new version",
    ),
    (
        "payments.bank_enabled",
        "Paiement bancaire activé",
        "Bank payment enabled",
    ),
    ("payments.cashier_name", "Caissier responsable", "Responsible cashier"),
    ("schools.identity", "Identité", "Identity"),
    ("schools.settings", "Paramètres", "Settings"),
    ("schools.currency", "Monnaie", "Currency"),
    ("schools.timezone", "Fuseau horaire", "Time zone"),
];

const CURRENT_LOCALE: &str = "i18n.locale";

/// Langue résolue pour la requête courante, posée par le middleware.
pub fn set_current(locale: Locale) {
    context::add(CURRENT_LOCALE, locale);
}

pub fn current() -> Locale {
    context::get(CURRENT_LOCALE).unwrap_or_default()
}

pub fn translate(locale: Locale, key: &str) -> &'static str {
    MESSAGES
        .iter()
        .find(|(candidate, _, _)| *candidate == key)
        .map(|(_, fr, en)| match locale {
            Locale::Fr => *fr,
            Locale::En => *en,
        })
        .unwrap_or("")
}

/// Toutes les traductions d'une langue, envoyées une fois par page Inertia.
pub fn translations(locale: Locale) -> BTreeMap<&'static str, &'static str> {
    MESSAGES
        .iter()
        .map(|(key, fr, en)| {
            let text = match locale {
                Locale::Fr => fr,
                Locale::En => en,
            };
            (*key, *text)
        })
        .collect()
}

/// Langue effective : le choix de l'utilisateur prime, puis celui de
/// l'établissement, puis le français.
pub fn resolve(user: Option<Locale>, school: Option<Locale>) -> Locale {
    user.or(school).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_is_translated_in_both_languages() {
        for (key, fr, en) in MESSAGES {
            assert!(!fr.trim().is_empty(), "missing french text for {key}");
            assert!(!en.trim().is_empty(), "missing english text for {key}");
        }
    }

    #[test]
    fn fallback_prefers_the_user_choice() {
        assert_eq!(resolve(Some(Locale::En), Some(Locale::Fr)), Locale::En);
        assert_eq!(resolve(None, Some(Locale::En)), Locale::En);
        assert_eq!(resolve(None, None), Locale::Fr);
    }

    #[test]
    fn translations_are_localized() {
        assert_eq!(translate(Locale::Fr, "schools.title"), "Établissements");
        assert_eq!(translate(Locale::En, "schools.title"), "Schools");
        assert_eq!(translations(Locale::En).get("common.save"), Some(&"Save"));
    }
}
