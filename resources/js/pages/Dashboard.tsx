import { Head, Link } from '@inertiajs/react';

import { Button, Card, EmptyState, PageHeader } from '../components/ui';
import AppLayout from '../layouts/AppLayout';
import { useTranslation } from '../lib/i18n';
import { referenceLabel, type School } from '../lib/types';

interface Props {
    schools: School[];
    isSuperAdmin: boolean;
}

export default function Dashboard({ schools, isSuperAdmin }: Props) {
    const { t, locale } = useTranslation();

    return (
        <AppLayout title={t('dashboard.title')}>
            <Head title={t('dashboard.title')} />

            <PageHeader
                title={t('dashboard.my_schools')}
                description={`${schools.length} ${t('schools.count')}`}
                actions={
                    isSuperAdmin ? (
                        <Link href="/admin/schools">
                            <Button variant="outline">{t('nav.schools')}</Button>
                        </Link>
                    ) : null
                }
            />

            {schools.length === 0 ? (
                <EmptyState>{t('schools.empty')}</EmptyState>
            ) : (
                <div className="grid gap-4 sm:grid-cols-2">
                    {schools.map((school) => (
                        <Card key={school.id} title={school.name}>
                            <p className="text-sm text-muted-foreground">
                                {referenceLabel(school.school_type, locale)} · {referenceLabel(school.region, locale)}
                            </p>
                            <p className="mt-1 text-sm text-muted-foreground">{school.arrondissement}</p>
                            <div className="mt-4 flex flex-wrap gap-2">
                                <Link href={`/schools/${school.id}`}>
                                    <Button variant="outline">{t('schools.view')}</Button>
                                </Link>
                                <Link href={`/schools/${school.id}/members`}>
                                    <Button variant="ghost">{t('nav.members')}</Button>
                                </Link>
                                <Link href={`/schools/${school.id}/payments`}>
                                    <Button variant="ghost">{t('nav.payments')}</Button>
                                </Link>
                            </div>
                        </Card>
                    ))}
                </div>
            )}
        </AppLayout>
    );
}
