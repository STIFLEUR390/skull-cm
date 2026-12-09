import { Head, Link } from '@inertiajs/react';

import { Badge, Button, Card, PageHeader } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { useTranslation } from '../../lib/i18n';
import { formatAmount, referenceLabel, type Locale, type Membership, type PaymentProcedure, type School } from '../../lib/types';

interface Props {
    school: School;
    procedure: PaymentProcedure | null;
    memberships: Membership[];
}

export default function SchoolShow({ school, procedure, memberships }: Props) {
    const { t, locale } = useTranslation();
    const name = (reference: Parameters<typeof referenceLabel>[0]) => referenceLabel(reference, locale as Locale);

    return (
        <AppLayout title={school.name} primaryColor={school.primary_color} schoolId={school.id}>
            <Head title={school.name} />

            <PageHeader
                title={school.name}
                description={`${name(school.school_type)} · ${name(school.region)}`}
                actions={
                    <Link href={`/admin/schools/${school.id}/edit`}>
                        <Button variant="outline">{t('common.edit')}</Button>
                    </Link>
                }
            />

            <div className="grid gap-4 lg:grid-cols-2">
                <Card title={t('schools.identity')}>
                    <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
                        <dt className="text-muted-foreground">{t('schools.slug')}</dt>
                        <dd>{school.slug}</dd>
                        <dt className="text-muted-foreground">{t('schools.ministry')}</dt>
                        <dd>{name(school.ministry)}</dd>
                        <dt className="text-muted-foreground">{t('schools.subsystem')}</dt>
                        <dd>{name(school.subsystem)}</dd>
                        <dt className="text-muted-foreground">{t('schools.authorization')}</dt>
                        <dd>{school.authorization_number ?? '—'}</dd>
                        <dt className="text-muted-foreground">{t('common.status')}</dt>
                        <dd>
                            <Badge tone={school.is_active ? 'success' : 'danger'}>
                                {school.is_active ? t('common.active') : t('common.inactive')}
                            </Badge>
                        </dd>
                    </dl>
                </Card>

                <Card title={t('schools.address')}>
                    <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
                        <dt className="text-muted-foreground">{t('schools.division')}</dt>
                        <dd>{name(school.division)}</dd>
                        <dt className="text-muted-foreground">{t('schools.arrondissement')}</dt>
                        <dd>{school.arrondissement}</dd>
                        <dt className="text-muted-foreground">{t('schools.address')}</dt>
                        <dd>{school.address ?? '—'}</dd>
                        <dt className="text-muted-foreground">{t('schools.phone')}</dt>
                        <dd>{school.phone ?? '—'}</dd>
                        <dt className="text-muted-foreground">{t('schools.email')}</dt>
                        <dd>{school.email ?? '—'}</dd>
                    </dl>
                </Card>

                <Card title={t('schools.settings')}>
                    <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
                        <dt className="text-muted-foreground">{t('schools.school_year')}</dt>
                        <dd>{school.active_school_year ?? '—'}</dd>
                        <dt className="text-muted-foreground">{t('schools.default_locale')}</dt>
                        <dd>{school.default_locale.toUpperCase()}</dd>
                        <dt className="text-muted-foreground">{t('schools.timezone')}</dt>
                        <dd>{school.timezone}</dd>
                        <dt className="text-muted-foreground">{t('schools.currency')}</dt>
                        <dd>{school.currency}</dd>
                    </dl>
                </Card>

                <Card title={t('payments.procedure')}>
                    {procedure ? (
                        <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
                            <dt className="text-muted-foreground">{t('payments.version')}</dt>
                            <dd>{procedure.version}</dd>
                            <dt className="text-muted-foreground">{t('payments.bank_enabled')}</dt>
                            <dd>{procedure.bank_payments_enabled ? t('common.yes') : t('common.no')}</dd>
                            <dt className="text-muted-foreground">{t('payments.validation_days')}</dt>
                            <dd>{procedure.validation_days}</dd>
                            <dt className="text-muted-foreground">{t('payments.cash_ceiling')}</dt>
                            <dd>{formatAmount(procedure.cash_ceiling, locale as Locale)}</dd>
                            <dt className="text-muted-foreground">{t('payments.steps')}</dt>
                            <dd>
                                <ol className="list-decimal pl-4">
                                    {procedure.steps.map((step) => (
                                        <li key={step}>{step}</li>
                                    ))}
                                </ol>
                            </dd>
                        </dl>
                    ) : (
                        <p className="text-sm text-muted-foreground">{t('payments.no_procedure')}</p>
                    )}
                    <div className="mt-4 flex flex-wrap gap-2">
                        <Link href={`/schools/${school.id}/payments`}>
                            <Button variant="outline">{t('payments.manage')}</Button>
                        </Link>
                        <Link href={`/schools/${school.id}/members`}>
                            <Button variant="ghost">{t('nav.members')}</Button>
                        </Link>
                    </div>
                </Card>
            </div>

            <div className="mt-6">
                <Card title={t('nav.members')}>
                    <ul className="flex flex-col gap-2 text-sm">
                        {memberships.map((membership) => (
                            <li key={membership.id} className="flex flex-wrap items-center justify-between gap-2">
                                <span>
                                    {membership.user?.name} <span className="text-muted-foreground">{membership.user?.email}</span>
                                </span>
                                <Badge>{t(`role.${membership.role}`)}</Badge>
                            </li>
                        ))}
                    </ul>
                </Card>
            </div>
        </AppLayout>
    );
}
