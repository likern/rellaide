import type {AppLocale} from './locale';

const loadedWaLocales = new Set<AppLocale>(['en']);

export async function ensureWebAwesomeLocale(locale: AppLocale): Promise<void> {
  if (loadedWaLocales.has(locale)) {
    return;
  }

  switch (locale) {
    case 'ru':
      await import('@awesome.me/webawesome/dist/translations/ru.js');
      break;

    case 'en':
      break;

    default:
      break;
  }

  loadedWaLocales.add(locale);
}
