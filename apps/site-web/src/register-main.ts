import '@awesome.me/webawesome/dist/styles/webawesome.css';
import '@rellabs/ui';
import {RegisterController} from '@rellabs/frontend-core';
import {HttpClient, RegisterHttpGateway} from '@rellabs/platform-http';
import type {
  RellaRegisterSubmitDetail,
  RellaProviderAuthDetail,
} from '@rellabs/ui';
import {bootstrapLocale} from './bootstrap';

void main();

import './auth/site-auth-flow';

function getApp() {
  const app = document.getElementById('app');
  if (!(app instanceof HTMLElement)) {
    throw new Error('Expected #app container in site-web document');
  }
  return app;
}

async function main() {
  await bootstrapLocale();

  const app = getApp();

  const flow = document.createElement('site-auth-flow');
  app.replaceChildren(flow);
}

void main();
