import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Alert, Badge, Button, Card, Checkbox, EmptyState, Field, Input, PageHeader, Textarea } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { useTranslation } from '../../lib/i18n';
import { formatAmount, type PaymentProcedure, type School } from '../../lib/types';

interface Props {
    school: School;
    current: PaymentProcedure | null;
    history: PaymentProcedure[];
}

export default function Procedure({ school, current, history }: Props) {
    const { t } = useTranslation();

    const form = useForm({
        bank_payments_enabled: current?.bank_payments_enabled ?? false,
        bank_name: current?.bank_name ?? '',
        bank_account_name: current?.bank_account_name ?? '',
        bank_account_number: current?.bank_account_number ?? '',
        steps: current?.steps?.length ? current.steps : [''],
        validation_days: String(current?.validation_days ?? 1),
        bordereau_template: current?.bordereau_template ?? '',
        cash_ceiling: String(current?.cash_ceiling ?? 0),
        cashier_name: current?.cashier_name ?? '',
    });

    const setStep = (index: number, value: string) => {
        const steps = [...form.data.steps];
        steps[index] = value;
        form.setData('steps', steps);
    };

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            steps: data.steps.map((step) => step.trim()).filter((step) => step !== ''),
            validation_days: Number(data.validation_days),
            cash_ceiling: Number(data.cash_ceiling),
        }));
        form.post(`/schools/${school.id}/payments`, { preserveScroll: true });
    };

    return (
        <AppLayout title={t('payments.procedure')} primaryColor={school.primary_color} schoolId={school.id}>
            <Head title={`${t('payments.procedure')} · ${school.name}`} />

            <PageHeader
                title={t('payments.procedure')}
                description={
                    current
                        ? `${t('payments.version')} ${current.version} · ${formatAmount(current.cash_ceiling, 'fr')}`
                        : t('payments.no_procedure')
                }
            />

            {form.errors.steps ? <Alert tone="danger">{form.errors.steps}</Alert> : null}
            {form.errors.bank_account_number ? <Alert tone="danger">{form.errors.bank_account_number}</Alert> : null}

            <form onSubmit={submit} className="flex flex-col gap-4">
                <Card title={t('payments.steps')}>
                    <p className="mb-3 text-sm text-muted-foreground">{t('payments.steps_hint')}</p>
                    <div className="flex flex-col gap-2">
                        {form.data.steps.map((step, index) => (
                            <div key={index} className="flex gap-2">
                                <Input
                                    aria-label={`${t('payments.steps')} ${index + 1}`}
                                    value={step}
                                    placeholder={t('payments.step_placeholder')}
                                    onChange={(event) => setStep(index, event.target.value)}
                                />
                                <Button
                                    variant="ghost"
                                    type="button"
                                    onClick={() => form.setData('steps', form.data.steps.filter((_, i) => i !== index))}
                                >
                                    {t('common.remove')}
                                </Button>
                            </div>
                        ))}
                    </div>
                    <div className="mt-3">
                        <Button variant="outline" type="button" onClick={() => form.setData('steps', [...form.data.steps, ''])}>
                            {t('payments.add_step')}
                        </Button>
                    </div>

                    <div className="mt-4 grid gap-4 sm:grid-cols-2">
                        <Field label={t('payments.validation_days')} htmlFor="validation_days" error={form.errors.validation_days}>
                            <Input
                                id="validation_days"
                                type="number"
                                min={0}
                                max={30}
                                value={form.data.validation_days}
                                onChange={(event) => form.setData('validation_days', event.target.value)}
                            />
                        </Field>
                        <Field label={t('payments.cash_ceiling')} htmlFor="cash_ceiling" error={form.errors.cash_ceiling} hint="XAF">
                            <Input
                                id="cash_ceiling"
                                type="number"
                                min={0}
                                step={1}
                                value={form.data.cash_ceiling}
                                onChange={(event) => form.setData('cash_ceiling', event.target.value)}
                            />
                        </Field>
                        <Field label={t('payments.cashier_name')} htmlFor="cashier_name" error={form.errors.cashier_name}>
                            <Input
                                id="cashier_name"
                                value={form.data.cashier_name}
                                onChange={(event) => form.setData('cashier_name', event.target.value)}
                            />
                        </Field>
                        <Field label={t('payments.bordereau')} htmlFor="bordereau_template" error={form.errors.bordereau_template}>
                            <Textarea
                                id="bordereau_template"
                                rows={3}
                                value={form.data.bordereau_template}
                                onChange={(event) => form.setData('bordereau_template', event.target.value)}
                            />
                        </Field>
                    </div>
                </Card>

                <Card title={t('payments.bank')}>
                    <Checkbox
                        label={t('payments.bank_enabled')}
                        checked={form.data.bank_payments_enabled}
                        onChange={(event) => form.setData('bank_payments_enabled', event.target.checked)}
                    />
                    {form.data.bank_payments_enabled ? (
                        <div className="mt-4 grid gap-4 sm:grid-cols-3">
                            <Field label={t('payments.bank_name')} htmlFor="bank_name" error={form.errors.bank_name}>
                                <Input
                                    id="bank_name"
                                    value={form.data.bank_name}
                                    onChange={(event) => form.setData('bank_name', event.target.value)}
                                />
                            </Field>
                            <Field label={t('payments.account_name')} htmlFor="bank_account_name" error={form.errors.bank_account_name}>
                                <Input
                                    id="bank_account_name"
                                    value={form.data.bank_account_name}
                                    onChange={(event) => form.setData('bank_account_name', event.target.value)}
                                />
                            </Field>
                            <Field label={t('payments.account_number')} htmlFor="bank_account_number" error={form.errors.bank_account_number}>
                                <Input
                                    id="bank_account_number"
                                    value={form.data.bank_account_number}
                                    onChange={(event) => form.setData('bank_account_number', event.target.value)}
                                />
                            </Field>
                        </div>
                    ) : null}
                </Card>

                <div>
                    <Button type="submit" disabled={form.processing}>
                        {t('payments.publish')}
                    </Button>
                </div>
            </form>

            <div className="mt-6">
                <Card title={t('payments.history')}>
                    {history.length === 0 ? (
                        <EmptyState>{t('payments.no_procedure')}</EmptyState>
                    ) : (
                        <ul className="flex flex-col gap-3 text-sm">
                            {history.map((procedure) => (
                                <li key={procedure.id} className="flex flex-wrap items-center gap-2">
                                    <Badge>{`${t('payments.version')} ${procedure.version}`}</Badge>
                                    <span className="text-muted-foreground">
                                        {procedure.steps.length} {t('payments.steps')} ·{' '}
                                        {procedure.bank_payments_enabled ? t('payments.bank_enabled') : t('payments.cash_only')}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    )}
                </Card>
            </div>
        </AppLayout>
    );
}
