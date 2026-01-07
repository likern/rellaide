import {LitElement, css, html} from 'lit';
import {customElement, property} from 'lit/decorators.js';

import '@awesome.me/webawesome/dist/components/button/button.js';
import '@awesome.me/webawesome/dist/components/card/card.js';
import '@awesome.me/webawesome/dist/components/divider/divider.js';
import '@awesome.me/webawesome/dist/components/icon/icon.js';
import '@awesome.me/webawesome/dist/components/input/input.js';

export interface RellaLoginSubmitDetail {
  email: string;
  password: string;
}

@customElement('test-rella-login')
export class TestRellaLogin extends LitElement {
  @property({type: Boolean})
  private accessor pending = false;

  @property({type: String})
  private accessor error = '';

  @property({type: String, attribute: 'forgot-href'})
  private accessor forgotHref = '#';

  @property({type: String, attribute: 'signup-href'})
  private accessor signupHref = '#';

  static styles = css`
    :host {
      display: block;
    }

    .card {
      inline-size: min(100%, 45ch);
      margin-inline: auto;
    }

    .stack {
      display: grid;
      gap: 1rem;
    }

    .social-grid {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(12ch, 1fr));
      gap: 0.75rem;
    }

    .error {
      color: #b00020;
      border: 1px solid #e7b5bf;
      background: #fff6f8;
      border-radius: 0.5rem;
      padding: 0.75rem 0.875rem;
    }
  `;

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

  render() {
    return html`
      <wa-card class="card">
        <form class="stack" @submit=${this.onSubmit}>
          <h2>Login</h2>

          ${this.error
            ? html`<div class="error" role="alert">${this.error}</div>`
            : null}

          <wa-input
            name="email"
            label="Email"
            type="email"
            autocomplete="email"
            ?disabled=${this.pending}
          ></wa-input>

          <wa-input
            name="password"
            label="Password"
            type="password"
            autocomplete="current-password"
            password-toggle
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

          <wa-divider></wa-divider>

          <p>Or sign in with:</p>

          <div class="social-grid">
            <wa-button appearance="outlined" type="button">
              <wa-icon slot="start" name="google" family="brands"></wa-icon>
              Google
            </wa-button>

            <wa-button appearance="outlined" type="button">
              <wa-icon slot="start" name="apple" family="brands"></wa-icon>
              Apple ID
            </wa-button>

            <wa-button appearance="outlined" type="button">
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

declare global {
  interface HTMLElementTagNameMap {
    'rella-login': TestRellaLogin;
  }

  interface GlobalEventHandlersEventMap {
    'login-submit': CustomEvent<RellaLoginSubmitDetail>;
  }
}
