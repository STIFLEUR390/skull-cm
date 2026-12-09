import { Head, Link } from '@inertiajs/react';

import { Badge, Button, EmptyState, PageHeader } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { useTranslation } from '../../lib/i18n';
import { referenceLabel, type School } from '../../lib/types';

interface Props {
    schools: School[];
}

export default function SchoolsIndex({ schools }: Props) {
    const { t, locale } = useTranslation();

    return (
        <AppLayout title={t('schools.list')}>
            <Head title={t('schools.list')} />

            <PageHeader
                title={t('schools.list')}
                description={`${schools.length} ${t('schools.count')}`}
                actions={
                    <Link href="/admin/schools/create">
                        <Button>{t('schools.create')}</Button>
                    </Link>
                }
            />

            {schools.length === 0 ? (
                <EmptyState>{t('schools.empty')}</EmptyState>
            ) : (
                <div className="overflow-x-auto rounded-lg border border-border-subtle bg-surface">
                    <table className="min-w-full text-sm">
                        <thead className="bg-surface-muted text-left">
                            <tr>
                                <th className="px-4 py-3 font-medium">{t('schools.name')}</th>
                                <th className="px-4 py-3 font-medium">{t('schools.type')}</th>
                                <th className="px-4 py-3 font-medium">{t('schools.region')}</th>
                                <th className="px-4 py-3 font-medium">{t('common.status')}</th>
                                <th className="px-4 py-3 font-medium">{t('common.actions')}</th>
                            </tr>
                        </thead>
                        <tbody>
                            {schools.map((school) => (
                                <tr key={school.id} className="border-t border-border-subtle">
                                    <td className="px-4 py-3">
                                        <Link href={`/admin/schools/${school.id}`} className="font-medium hover:underline">
                                            {school.name}
                                        </Link>
                                        <p className="text-xs text-muted-foreground">{school.slug}</p>
                                    </td>
                                    <td className="px-4 py-3">{referenceLabel(school.school_type, locale)}</td>
                                    <td className="px-4 py-3">{referenceLabel(school.region, locale)}</td>
                                    <td className="px-4 py-3">
                                        <Badge tone={school.is_active ? 'success' : 'danger'}>
                                            {school.is_active ? t('common.active') : t('common.inactive')}
                                        </Badge>
                                    </td>
                                    <td className="px-4 py-3">
                                        <div className="flex flex-wrap gap-2">
                                            <Link href={`/admin/schools/${school.id}`}>
                                                <Button variant="ghost">{t('schools.view')}</Button>
                                            </Link>
                                            <Link href={`/admin/schools/${school.id}/edit`}>
                                                <Button variant="ghost">{t('common.edit')}</Button>
                                            </Link>
                                        </div>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </AppLayout>
    );
}
