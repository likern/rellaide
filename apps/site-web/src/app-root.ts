import { html, render } from 'lit';
import { makeHttpAuthPort } from '@rellabs/platform-http';
import './pages/landing-page';
import './pages/login-page';
import './pages/register-page';

const auth = makeHttpAuthPort({
  baseUrl: '/api',
});

export function renderSiteApp(container: HTMLElement) {
  render(html`<site-router .auth=${auth}></site-router>`, container);
}
