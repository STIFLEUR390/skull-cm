import type { ButtonHTMLAttributes, InputHTMLAttributes, ReactNode, SelectHTMLAttributes, TextareaHTMLAttributes } from 'react';

/** Primitives partagées, alignées sur les tokens de `app.css`. */

type ButtonVariant = 'primary' | 'outline' | 'ghost' | 'danger';

const buttonVariants: Record<ButtonVariant, string> = {
    primary: 'bg-primary text-primary-foreground hover:opacity-90',
    outline: 'border border-border-subtle bg-surface text-foreground hover:bg-surface-muted',
    ghost: 'text-foreground hover:bg-surface-muted',
    danger: 'bg-danger text-white hover:opacity-90',
};

export function Button({
    variant = 'primary',
    className = '',
    ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: ButtonVariant }) {
    return (
        <button
            {...props}
            className={`inline-flex min-h-11 items-center justify-center gap-2 rounded-md px-4 text-sm font-medium transition disabled:cursor-not-allowed disabled:opacity-60 ${buttonVariants[variant]} ${className}`}
        />
    );
}

export function Field({ label, htmlFor, error, hint, children }: { label: string; htmlFor?: string; error?: string; hint?: string; children: ReactNode }) {
    return (
        <div className="flex flex-col gap-1">
            <label className="text-sm font-medium" htmlFor={htmlFor}>
                {label}
            </label>
            {children}
            {hint && !error && <p className="text-xs text-muted-foreground">{hint}</p>}
            {error && (
                <p className="text-xs text-danger" role="alert">
                    {error}
                </p>
            )}
        </div>
    );
}

const controlClass =
    'min-h-11 w-full rounded-md border border-border-subtle bg-surface px-3 text-sm text-foreground focus:border-primary focus:outline-none focus:ring-2 focus:ring-primary/30';

export function Input({ className = '', ...props }: InputHTMLAttributes<HTMLInputElement>) {
    return <input {...props} className={`${controlClass} ${className}`} />;
}

export function Select({ className = '', ...props }: SelectHTMLAttributes<HTMLSelectElement>) {
    return <select {...props} className={`${controlClass} ${className}`} />;
}

export function Textarea({ className = '', ...props }: TextareaHTMLAttributes<HTMLTextAreaElement>) {
    return <textarea {...props} className={`${controlClass} min-h-24 py-2 ${className}`} />;
}

export function Checkbox({ label, ...props }: InputHTMLAttributes<HTMLInputElement> & { label: string }) {
    return (
        <label className="flex min-h-11 items-center gap-2 text-sm">
            <input type="checkbox" {...props} className="size-5 rounded border-border-subtle" />
            {label}
        </label>
    );
}

export function Card({ title, actions, children }: { title?: string; actions?: ReactNode; children: ReactNode }) {
    return (
        <section className="rounded-lg border border-border-subtle bg-surface p-5">
            {(title || actions) && (
                <header className="mb-4 flex flex-wrap items-center justify-between gap-2">
                    {title && <h2 className="text-base font-semibold">{title}</h2>}
                    {actions}
                </header>
            )}
            {children}
        </section>
    );
}

export function Badge({ children, tone = 'neutral' }: { children: ReactNode; tone?: 'neutral' | 'success' | 'warning' | 'danger' }) {
    const tones = {
        neutral: 'bg-surface-muted text-muted-foreground',
        success: 'bg-success/10 text-success',
        warning: 'bg-warning/10 text-warning',
        danger: 'bg-danger/10 text-danger',
    };

    return <span className={`inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium ${tones[tone]}`}>{children}</span>;
}

export function Alert({ tone = 'info', children }: { tone?: 'info' | 'danger'; children: ReactNode }) {
    const tones = {
        info: 'border-primary/30 bg-primary/5 text-foreground',
        danger: 'border-danger/40 bg-danger/5 text-danger',
    };

    return (
        <div role="alert" className={`rounded-md border px-4 py-3 text-sm ${tones[tone]}`}>
            {children}
        </div>
    );
}

export function PageHeader({ title, description, actions }: { title: string; description?: string; actions?: ReactNode }) {
    return (
        <div className="mb-6 flex flex-wrap items-start justify-between gap-3">
            <div>
                <h1 className="text-xl font-semibold tracking-tight">{title}</h1>
                {description && <p className="mt-1 text-sm text-muted-foreground">{description}</p>}
            </div>
            {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
        </div>
    );
}

export function EmptyState({ children }: { children: ReactNode }) {
    return <p className="rounded-md border border-dashed border-border-subtle px-4 py-8 text-center text-sm text-muted-foreground">{children}</p>;
}
