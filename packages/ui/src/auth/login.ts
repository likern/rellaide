import {LitElement, html, css, unsafeCSS} from 'lit';
import {customElement, property, state} from 'lit/decorators.js';
import type {TemplateResult} from 'lit';

import '@awesome.me/webawesome/dist/components/button/button.js';
import '@awesome.me/webawesome/dist/components/icon/icon.js';
import '@awesome.me/webawesome/dist/components/popover/popover.js';
import '@awesome.me/webawesome/dist/components/input/input.js';
import '@awesome.me/webawesome/dist/components/textarea/textarea.js';
import '@awesome.me/webawesome/dist/components/card/card.js';

// @ts-ignore
import utils from '@awesome.me/webawesome/dist/styles/utilities.css?inline';

export interface RellaLoginSubmitDetail {
  email: string;
  password: string;
}

@customElement('rella-login')
export class RellaLogin extends LitElement {
  @property({type: Boolean})
  private accessor pending = false;

  @property({type: String})
  private accessor error = '';

  @property({type: String, attribute: 'forgot-href'})
  private accessor forgotHref = '#';

  @property({type: String, attribute: 'signup-href'})
  private accessor signupHref = '#';

  static styles = [
    css`
      ${unsafeCSS(utils)}
    `,
    css`
      .my-wa-card {
        inline-size: min(100%, 45ch);
        margin-inline: auto;
        /*width: 200px;*/
        /*max-width: 200px;*/
      }
    `,
  ];

  private onSubmit(event: SubmitEvent) {
    event.preventDefault();

    const emailInput = this.renderRoot.querySelector(
      'wa-input[name="email"]'
    ) as any | null;

    const passwordInput = this.renderRoot.querySelector(
      'wa-input[name="password"]'
    ) as any | null;

    const email = String(emailInput?.value ?? '').trim();
    const password = String(passwordInput?.value ?? '');

    this.dispatchEvent(
      new CustomEvent<RellaLoginSubmitDetail>('login-submit', {
        detail: {email, password},
        bubbles: true,
        composed: true,
      })
    );
  }

  render(): TemplateResult {
    return html`
      <wa-card style="max-width: 45ch; margin: 0 auto">
        <form class="wa-stack" @submit=${this.onSubmit}>
          <h2 class="wa-heading-l">Login</h2>

          ${this.error
            ? html`<div class="error" role="alert">${this.error}</div>`
            : null}

          <wa-input
            name="email"
            type="email"
            label="Email"
            autocomplete="email"
            ?disabled=${this.pending}
          ></wa-input>

          <wa-input
            name="password"
            type="password"
            label="Password"
            autocomplete="current-password"
            password-toggle
            required
            ?disabled=${this.pending}
          ></wa-input>

          <a href=${this.forgotHref}>Having trouble signing in?</a>

          <wa-button
            type="submit"
            appearance="filled"
            ?disabled=${this.pending}
          >
            ${this.pending ? 'Signing in...' : 'Sign in'}
          </wa-button>

          <!--<wa-button>Sign in</wa-button>-->

          <wa-divider></wa-divider>

          <p>Or sign in with:</p>

          <div class="wa-grid" style="--min-column-size: 12ch;">
            <wa-button appearance="outlined">
              <wa-icon slot="start" name="google" family="brands"></wa-icon>
              Google
            </wa-button>

            <wa-button appearance="outlined">
              <wa-icon slot="start" name="apple" family="brands"></wa-icon>
              Apple ID
            </wa-button>

            <wa-button appearance="outlined">
              <wa-icon slot="start" name="facebook" family="brands"></wa-icon>
              Facebook
            </wa-button>
          </div>

          <p>
            Don't have an account? <a href=${this.signupHref}>Create one</a>
          </p>
        </form>
      </wa-card>
    `;
  }
}
