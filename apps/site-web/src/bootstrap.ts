import '@awesome.me/webawesome/dist/styles/webawesome.css';

import {initAppLocale} from '@rellabs/i18n';

let localeInitialized = false;

export async function bootstrapLocale(): Promise<void> {
  if (!localeInitialized) {
    localeInitialized = true;
    await initAppLocale('ru');
  }
}
