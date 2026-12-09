export type Locale = 'fr' | 'en';

export interface Reference {
    id: number;
    code: string;
    name_fr: string;
    name_en: string;
}

export interface School {
    id: number;
    name: string;
    slug: string;
    school_type_id: number;
    ministry_id: number;
    subsystem_id: number;
    region_id: number;
    division_id: number;
    arrondissement: string;
    authorization_number: string | null;
    address: string | null;
    phone: string | null;
    email: string | null;
    logo_path: string | null;
    active_school_year: string | null;
    default_locale: Locale;
    currency: string;
    timezone: string;
    primary_color: string;
    is_active: boolean;
    school_type?: Reference;
    ministry?: Reference;
    subsystem?: Reference;
    region?: Reference;
    division?: Reference;
}

export interface Membership {
    id: number;
    user_id: number;
    school_id: number;
    role: string;
    status: string;
    user?: { id: number; name: string; email: string };
}

export interface PaymentProcedure {
    id: number;
    school_id: number;
    version: number;
    bank_payments_enabled: boolean;
    bank_name: string | null;
    bank_account_name: string | null;
    bank_account_number: string | null;
    steps: string[];
    validation_days: number;
    bordereau_template: string | null;
    cash_ceiling: number;
    cashier_name: string | null;
}

export const ROLES = [
    'director',
    'censor',
    'discipline_master',
    'bursar',
    'cashier',
    'department_head',
    'teacher',
    'librarian',
    'parent',
    'student',
] as const;

export function referenceLabel(reference: Reference | undefined, locale: Locale): string {
    if (!reference) {
        return '';
    }

    return locale === 'fr' ? reference.name_fr : reference.name_en;
}

export function formatAmount(amount: number, locale: Locale): string {
    return new Intl.NumberFormat(locale === 'fr' ? 'fr-CM' : 'en-CM', {
        style: 'currency',
        currency: 'XAF',
        maximumFractionDigits: 0,
    }).format(amount);
}
