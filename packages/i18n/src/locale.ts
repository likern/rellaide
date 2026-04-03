export const appLocales = ['en', 'ru'] as const;

export type AppLocale = (typeof appLocales)[number];
export type AppDir = 'ltr' | 'rtl';

export interface LocaleMeta {
  dir: AppDir;
  label: string;
}

export const localeMeta: Record<AppLocale, LocaleMeta> = {
  en: {
    dir: 'ltr',
    label: 'English',
  },
  ru: {
    dir: 'ltr',
    label: 'Русский',
  },
};

export const defaultLocale: AppLocale = 'en';

export function isAppLocale(value: string): value is AppLocale {
  return (appLocales as readonly string[]).includes(value);
}

export function coerceAppLocale(value: string | null | undefined): AppLocale {
  if (!value) {
    return defaultLocale;
  }

  const normalized = value.toLowerCase();

  if (normalized.startsWith('ru')) {
    return 'ru';
  }

  if (normalized.startsWith('en')) {
    return 'en';
  }

  return defaultLocale;
}
