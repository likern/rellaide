import {configureLocalization} from '@lit/localize';

import {sourceLocale, targetLocales} from './generated/locale-codes';

export const {getLocale: getLitLocale, setLocale: setLitLocale} =
  configureLocalization({
    sourceLocale,
    targetLocales,
    loadLocale: async (locale) => {
      switch (locale) {
        case 'ru':
          return import('./generated/locales/ru');

        default:
          throw new Error(`Unsupported locale for Lit Localize: ${locale}`);
      }
    },
  });
