import { usePage } from '@inertiajs/react';

export type Locale = 'fr' | 'en';

export interface SessionUser {
    id: number;
    name: string;
    email: string;
    is_super_admin: boolean;
    locale: Locale | null;
}

export interface SharedProps {
    name: string;
    status: string | null;
    locale: Locale;
    translations: Record<string, string>;
    auth: { user: SessionUser | null };
    errors: Record<string, string>;
    [key: string]: unknown;
}

export function useTranslation() {
    const page = usePage<SharedProps>();
    const locale: Locale = page.props.locale ?? 'fr';

    const t = (key: string) => page.props.translations?.[key] ?? key;

    return { t, locale, user: page.props.auth?.user ?? null };
}
