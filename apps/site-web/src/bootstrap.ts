// import { renderSiteApp } from './app-root';

// renderSiteApp(document.getElementById('app')!);

import '@awesome.me/webawesome/dist/styles/webawesome.css';

import {initAppLocale} from '@rellabs/i18n';

import {renderSiteApp} from './app-root';

async function bootstrap(): Promise<void> {
  const container = document.getElementById('app');

  if (!(container instanceof HTMLElement)) {
    throw new Error('Expected #app container in site-web document');
  }

  await initAppLocale('ru');

  renderSiteApp(container);
}

void bootstrap();
