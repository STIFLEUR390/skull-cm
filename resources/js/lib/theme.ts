export type Theme = 'light' | 'dark' | 'system';

const STORAGE_KEY = 'skull-theme';

export function currentTheme(): Theme {
    if (typeof localStorage === 'undefined') {
        return 'system';
    }

    const stored = localStorage.getItem(STORAGE_KEY);

    return stored === 'light' || stored === 'dark' ? stored : 'system';
}

export function applyTheme(theme: Theme) {
    if (typeof document === 'undefined' || typeof window === 'undefined') {
        return;
    }

    const dark =
        theme === 'dark' ||
        (theme === 'system' && window.matchMedia('(prefers-color-scheme: dark)').matches);

    document.documentElement.classList.toggle('dark', dark);
    document.documentElement.classList.toggle('light', theme === 'light');
}

export function setTheme(theme: Theme) {
    if (typeof localStorage !== 'undefined') {
        localStorage.setItem(STORAGE_KEY, theme);
    }

    applyTheme(theme);
}

/** Applique le thème avant le rendu React pour éviter le clignotement. */
export function bootTheme() {
    applyTheme(currentTheme());
}
