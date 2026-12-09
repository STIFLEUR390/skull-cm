import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Card, Checkbox, Field, Input, PageHeader, Select } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { useTranslation } from '../../lib/i18n';
import { referenceLabel, type Locale, type Reference, type School } from '../../lib/types';

interface References {
    schoolTypes: Reference[];
    ministries: Reference[];
    subsystems: Reference[];
    regions: Reference[];
    divisions: Reference[];
    locales: Locale[];
}

interface Props {
    school: School | null;
    references: References;
}

interface FormData {
    name: string;
    slug: string;
    school_type_id: string;
    ministry_id: string;
    subsystem_id: string;
    region_id: string;
    division_id: string;
    arrondissement: string;
    authorization_number: string;
    address: string;
    phone: string;
    email: string;
    active_school_year: string;
    default_locale: Locale;
    is_active: boolean;
}

export default function SchoolForm({ school, references }: Props) {
    const { t, locale } = useTranslation();
    const editing = school !== null;

    const form = useForm<FormData>({
        name: school?.name ?? '',
        slug: school?.slug ?? '',
        school_type_id: String(school?.school_type_id ?? references.schoolTypes[0]?.id ?? ''),
        ministry_id: String(school?.ministry_id ?? references.ministries[0]?.id ?? ''),
        subsystem_id: String(school?.subsystem_id ?? references.subsystems[0]?.id ?? ''),
        region_id: String(school?.region_id ?? references.regions[0]?.id ?? ''),
        division_id: String(school?.division_id ?? references.divisions[0]?.id ?? ''),
        arrondissement: school?.arrondissement ?? '',
        authorization_number: school?.authorization_number ?? '',
        address: school?.address ?? '',
        phone: school?.phone ?? '',
        email: school?.email ?? '',
        active_school_year: school?.active_school_year ?? '',
        default_locale: school?.default_locale ?? 'fr',
        is_active: school?.is_active ?? true,
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();

        if (school) {
            form.patch(`/admin/schools/${school.id}`);
        } else {
            form.post('/admin/schools');
        }
    };

    const title = editing ? t('schools.edit') : t('schools.create');

    return (
        <AppLayout title={title} primaryColor={school?.primary_color ?? null} schoolId={school?.id ?? null}>
            <Head title={title} />

            <PageHeader
                title={title}
                actions={
                    <Link href="/admin/schools">
                        <Button variant="outline">{t('common.back')}</Button>
                    </Link>
                }
            />

            <form onSubmit={submit} className="flex flex-col gap-4">
                <Card title={t('schools.name')}>
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label={t('schools.name')} htmlFor="name" error={form.errors.name}>
                            <Input id="name" value={form.data.name} onChange={(event) => form.setData('name', event.target.value)} required />
                        </Field>
                        <Field label={t('schools.slug')} htmlFor="slug" error={form.errors.slug} hint="lycee-demo">
                            <Input id="slug" value={form.data.slug} onChange={(event) => form.setData('slug', event.target.value)} required />
                        </Field>
                        <Field label={t('schools.type')} htmlFor="school_type_id" error={form.errors.school_type_id}>
                            <Select
                                id="school_type_id"
                                value={form.data.school_type_id}
                                onChange={(event) => form.setData('school_type_id', event.target.value)}
                            >
                                {references.schoolTypes.map((type) => (
                                    <option key={type.id} value={type.id}>
                                        {referenceLabel(type, locale)}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <Field label={t('schools.ministry')} htmlFor="ministry_id" error={form.errors.ministry_id}>
                            <Select
                                id="ministry_id"
                                value={form.data.ministry_id}
                                onChange={(event) => form.setData('ministry_id', event.target.value)}
                            >
                                {references.ministries.map((ministry) => (
                                    <option key={ministry.id} value={ministry.id}>
                                        {referenceLabel(ministry, locale)}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <Field label={t('schools.subsystem')} htmlFor="subsystem_id" error={form.errors.subsystem_id}>
                            <Select
                                id="subsystem_id"
                                value={form.data.subsystem_id}
                                onChange={(event) => form.setData('subsystem_id', event.target.value)}
                            >
                                {references.subsystems.map((subsystem) => (
                                    <option key={subsystem.id} value={subsystem.id}>
                                        {referenceLabel(subsystem, locale)}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <Field label={t('schools.authorization')} htmlFor="authorization_number" error={form.errors.authorization_number}>
                            <Input
                                id="authorization_number"
                                value={form.data.authorization_number}
                                onChange={(event) => form.setData('authorization_number', event.target.value)}
                            />
                        </Field>
                    </div>
                </Card>

                <Card title={t('schools.address')}>
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label={t('schools.region')} htmlFor="region_id" error={form.errors.region_id}>
                            <Select id="region_id" value={form.data.region_id} onChange={(event) => form.setData('region_id', event.target.value)}>
                                {references.regions.map((region) => (
                                    <option key={region.id} value={region.id}>
                                        {referenceLabel(region, locale)}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <Field label={t('schools.division')} htmlFor="division_id" error={form.errors.division_id}>
                            <Select
                                id="division_id"
                                value={form.data.division_id}
                                onChange={(event) => form.setData('division_id', event.target.value)}
                            >
                                {references.divisions.map((division) => (
                                    <option key={division.id} value={division.id}>
                                        {referenceLabel(division, locale)}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <Field label={t('schools.arrondissement')} htmlFor="arrondissement" error={form.errors.arrondissement}>
                            <Input
                                id="arrondissement"
                                value={form.data.arrondissement}
                                onChange={(event) => form.setData('arrondissement', event.target.value)}
                                required
                            />
                        </Field>
                        <Field label={t('schools.address')} htmlFor="address" error={form.errors.address}>
                            <Input id="address" value={form.data.address} onChange={(event) => form.setData('address', event.target.value)} />
                        </Field>
                        <Field label={t('schools.phone')} htmlFor="phone" error={form.errors.phone}>
                            <Input id="phone" type="tel" value={form.data.phone} onChange={(event) => form.setData('phone', event.target.value)} />
                        </Field>
                        <Field label={t('schools.email')} htmlFor="email" error={form.errors.email}>
                            <Input id="email" type="email" value={form.data.email} onChange={(event) => form.setData('email', event.target.value)} />
                        </Field>
                    </div>
                </Card>

                <Card title={t('common.status')}>
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label={t('schools.school_year')} htmlFor="active_school_year" error={form.errors.active_school_year}>
                            <Input
                                id="active_school_year"
                                placeholder="2026-2027"
                                value={form.data.active_school_year}
                                onChange={(event) => form.setData('active_school_year', event.target.value)}
                            />
                        </Field>
                        <Field label={t('schools.default_locale')} htmlFor="default_locale" error={form.errors.default_locale}>
                            <Select
                                id="default_locale"
                                value={form.data.default_locale}
                                onChange={(event) => form.setData('default_locale', event.target.value as Locale)}
                            >
                                {references.locales.map((code) => (
                                    <option key={code} value={code}>
                                        {code.toUpperCase()}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <Checkbox
                            label={t('schools.is_active')}
                            checked={form.data.is_active}
                            onChange={(event) => form.setData('is_active', event.target.checked)}
                        />
                    </div>
                </Card>

                <div className="flex flex-wrap gap-2">
                    <Button type="submit" disabled={form.processing}>
                        {t('common.save')}
                    </Button>
                    <Link href="/admin/schools">
                        <Button variant="outline" type="button">
                            {t('common.cancel')}
                        </Button>
                    </Link>
                </div>
            </form>
        </AppLayout>
    );
}
