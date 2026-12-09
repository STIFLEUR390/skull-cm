import { Head, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Badge, Button, Card, EmptyState, Field, Input, PageHeader, Select } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { useTranslation } from '../../lib/i18n';
import { ROLES, type Membership, type School } from '../../lib/types';

interface Props {
    school: School;
    memberships: Membership[];
}

export default function Members({ school, memberships }: Props) {
    const { t } = useTranslation();

    const form = useForm({ email: '', role: 'teacher' as string });

    const invite = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/schools/${school.id}/members`, {
            preserveScroll: true,
            onSuccess: () => form.reset('email'),
        });
    };

    const change = (membership: Membership, data: { role?: string; status?: string }) => {
        router.patch(`/schools/${school.id}/members/${membership.id}`, data, { preserveScroll: true });
    };

    const remove = (membership: Membership) => {
        router.delete(`/schools/${school.id}/members/${membership.id}`, { preserveScroll: true });
    };

    return (
        <AppLayout title={t('nav.members')} primaryColor={school.primary_color} schoolId={school.id}>
            <Head title={`${t('nav.members')} · ${school.name}`} />

            <PageHeader title={t('members.title')} description={school.name} />

            <Card title={t('members.invite')}>
                <form onSubmit={invite} className="grid items-end gap-4 sm:grid-cols-[2fr_1fr_auto]">
                    <Field label={t('members.email')} htmlFor="email" error={form.errors.email}>
                        <Input
                            id="email"
                            type="email"
                            value={form.data.email}
                            onChange={(event) => form.setData('email', event.target.value)}
                            required
                        />
                    </Field>
                    <Field label={t('members.role')} htmlFor="role" error={form.errors.role}>
                        <Select id="role" value={form.data.role} onChange={(event) => form.setData('role', event.target.value)}>
                            {ROLES.filter((role) => role !== 'parent' && role !== 'student').map((role) => (
                                <option key={role} value={role}>
                                    {t(`role.${role}`)}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Button type="submit" disabled={form.processing}>
                        {t('members.invite')}
                    </Button>
                </form>
            </Card>

            <div className="mt-4">
                {memberships.length === 0 ? (
                    <EmptyState>{t('members.empty')}</EmptyState>
                ) : (
                    <div className="overflow-x-auto rounded-lg border border-border-subtle bg-surface">
                        <table className="min-w-full text-sm">
                            <thead className="bg-surface-muted text-left">
                                <tr>
                                    <th className="px-4 py-3 font-medium">{t('members.name')}</th>
                                    <th className="px-4 py-3 font-medium">{t('members.role')}</th>
                                    <th className="px-4 py-3 font-medium">{t('common.status')}</th>
                                    <th className="px-4 py-3 font-medium">{t('common.actions')}</th>
                                </tr>
                            </thead>
                            <tbody>
                                {memberships.map((membership) => (
                                    <tr key={membership.id} className="border-t border-border-subtle align-top">
                                        <td className="px-4 py-3">
                                            <p className="font-medium">{membership.user?.name}</p>
                                            <p className="text-xs text-muted-foreground">{membership.user?.email}</p>
                                        </td>
                                        <td className="px-4 py-3">
                                            <Select
                                                aria-label={t('members.role')}
                                                value={membership.role}
                                                onChange={(event) => change(membership, { role: event.target.value })}
                                            >
                                                {ROLES.map((role) => (
                                                    <option key={role} value={role}>
                                                        {t(`role.${role}`)}
                                                    </option>
                                                ))}
                                            </Select>
                                        </td>
                                        <td className="px-4 py-3">
                                            <Badge tone={membership.status === 'active' ? 'success' : 'warning'}>
                                                {t(`members.${membership.status}`)}
                                            </Badge>
                                        </td>
                                        <td className="px-4 py-3">
                                            <div className="flex flex-wrap gap-2">
                                                <Button
                                                    variant="ghost"
                                                    onClick={() =>
                                                        change(membership, { status: membership.status === 'active' ? 'suspended' : 'active' })
                                                    }
                                                >
                                                    {membership.status === 'active' ? t('members.suspend') : t('members.activate')}
                                                </Button>
                                                <Button variant="danger" onClick={() => remove(membership)}>
                                                    {t('common.remove')}
                                                </Button>
                                            </div>
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>
        </AppLayout>
    );
}
