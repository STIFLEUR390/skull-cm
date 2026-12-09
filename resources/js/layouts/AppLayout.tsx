import { Link, router, usePage } from '@inertiajs/react';
import type { CSSProperties, ReactNode } from 'react';
import { useState } from 'react';

import { Button } from '../components/ui';
import { useTranslation } from '../lib/i18n';
import { currentTheme, setTheme, type Theme } from '../lib/theme';

interface LayoutProps {
    title: string;
    children: ReactNode;
    /** Couleur propre à l'établissement affiché. */
    primaryColor?: string | null;
    schoolId?: number | null;
}

export default function AppLayout({ title, children, primaryColor, schoolId }: LayoutProps) {
    const { t, locale, user } = useTranslation();
    const page = usePage();
    const status = page.props.status as string | null;
    const [theme, setThemeState] = useState<Theme>(currentTheme());

    const switchTheme = () => {
        const next: Theme = theme === 'dark' ? 'light' : theme === 'light' ? 'system' : 'dark';

        setThemeState(next);
        setTheme(next);
    };

    const switchLocale = () => {
        router.post('/locale', { locale: locale === 'fr' ? 'en' : 'fr' }, { preserveScroll: true });
    };

    return (
        <div
            className="min-h-screen bg-surface-muted text-foreground"
            style={primaryColor ? ({ '--school-primary': primaryColor } as CSSProperties) : undefined}
        >
            <header className="border-b border-border-subtle bg-surface">
                <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-3 px-4 py-3">
                    <div className="flex items-center gap-4">
                        <Link href="/dashboard" className="text-sm font-semibold tracking-tight">
                            {t('app.name')}
                        </Link>
                        {user?.is_super_admin && (
                            <Link href="/admin/schools" className="text-sm text-muted-foreground hover:text-foreground">
                                {t('nav.schools')}
                            </Link>
                        )}
                        {schoolId && (
                            <>
                                <Link href={`/schools/${schoolId}/members`} className="text-sm text-muted-foreground hover:text-foreground">
                                    {t('nav.members')}
                                </Link>
                                <Link href={`/schools/${schoolId}/payments`} className="text-sm text-muted-foreground hover:text-foreground">
                                    {t('nav.payments')}
                                </Link>
                            </>
                        )}
                    </div>

                    <div className="flex items-center gap-2">
                        <Button variant="ghost" onClick={switchLocale} aria-label={t('common.language')}>
                            {locale === 'fr' ? 'FR' : 'EN'}
                        </Button>
                        <Button variant="ghost" onClick={switchTheme} aria-label={t('common.theme')}>
                            {theme === 'dark' ? '🌙' : theme === 'light' ? '☀️' : '🌗'}
                        </Button>
                    </div>
                </div>
            </header>

            <main className="mx-auto max-w-6xl px-4 py-8">
                <h1 className="mb-6 text-2xl font-semibold tracking-tight">{title}</h1>
                {status && (
                    <div className="mb-4 rounded-md border border-primary/30 bg-primary/5 px-4 py-3 text-sm">{status}</div>
                )}
                {children}
            </main>
        </div>
    );
}
