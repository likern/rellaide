import {LitElement, html, css, unsafeCSS, nothing} from 'lit';
import {customElement, property} from 'lit/decorators.js';
import type {TemplateResult} from 'lit';

import {LocalizedElement, msg, str} from '@rellabs/i18n';

import '@awesome.me/webawesome/dist/components/button/button.js';
import '@awesome.me/webawesome/dist/components/card/card.js';
import '@awesome.me/webawesome/dist/components/divider/divider.js';
import '@awesome.me/webawesome/dist/components/icon/icon.js';
import '@awesome.me/webawesome/dist/components/input/input.js';

// @ts-ignore
import utils from '@awesome.me/webawesome/dist/styles/utilities.css?inline';

export interface RellaRegisterSubmitDetail {
  email: string;
  password: string;
  confirmPassword: string;
}

export interface RellaProviderAuthDetail {
  provider: 'vk' | 'yandex' | 'mail';
}

@customElement('rella-register')
export class RellaRegister extends LocalizedElement {
  @property({type: Boolean})
  private accessor pending = false;

  @property({type: String})
  private accessor error = '';

  @property({type: Number, attribute: 'password-min-length'})
  private accessor passwordMinLength = 15;

  @property({type: Boolean, attribute: 'providers-enabled'})
  private accessor providersEnabled = false;

  static styles = [
    css`
      ${unsafeCSS(utils)}
    `,
    css`
      :host {
        display: block;
      }

      .card {
        inline-size: min(100%, 45ch);
        margin-inline: auto;
      }

      .error {
        color: #b00020;
        border: 1px solid #e7b5bf;
        background: #fff6f8;
        border-radius: 0.5rem;
        padding: 0.75rem 0.875rem;
      }

      .hint {
        margin: 0;
        color: #5f6773;
        font-size: 0.95rem;
      }
    `,
  ];

  private onSubmit(event: SubmitEvent) {
    event.preventDefault();

    const form = event.currentTarget as HTMLFormElement;
    if (!form.reportValidity()) {
      return;
    }

    const emailInput = this.renderRoot.querySelector(
      'wa-input[name="email"]'
    ) as any | null;

    const passwordInput = this.renderRoot.querySelector(
      'wa-input[name="password"]'
    ) as any | null;

    const confirmPasswordInput = this.renderRoot.querySelector(
      'wa-input[name="confirmPassword"]'
    ) as any | null;

    const email = String(emailInput?.value ?? '').trim();
    const password = String(passwordInput?.value ?? '');
    const confirmPassword = String(confirmPasswordInput?.value ?? '');

    this.dispatchEvent(
      new CustomEvent<RellaRegisterSubmitDetail>('register-submit', {
        detail: {email, password, confirmPassword},
        bubbles: true,
        composed: true,
      })
    );
  }

  private emitProvider(provider: 'vk' | 'yandex' | 'mail') {
    this.dispatchEvent(
      new CustomEvent<RellaProviderAuthDetail>('provider-auth', {
        detail: {provider},
        bubbles: true,
        composed: true,
      })
    );
  }

  private emitShowLogin(event: Event) {
    event.preventDefault();
    this.dispatchEvent(
      new CustomEvent('show-login', {
        bubbles: true,
        composed: true,
      })
    );
  }

  private get localize() {
    return {
      password: msg('Password'),
      email: msg('Email'),
      confirm: msg('Confirm password'),
    };
  }

  renderProviders(): TemplateResult | typeof nothing {
    let providers = html`
      <wa-divider></wa-divider>

      <p>${msg('Or continue with:')}</p>

      <div class="wa-grid" style="--min-column-size: 12ch;">
        <wa-button
          appearance="outlined"
          type="button"
          @click=${() => this.emitProvider('vk')}
        >
          <wa-icon slot="start" name="vk" family="brands"></wa-icon>
          VK ID
        </wa-button>

        <wa-button
          appearance="outlined"
          type="button"
          @click=${() => this.emitProvider('yandex')}
        >
          Yandex ID
        </wa-button>

        <wa-button
          appearance="outlined"
          type="button"
          @click=${() => this.emitProvider('mail')}
        >
          Mail ID
        </wa-button>
      </div>
    `;

    return this.providersEnabled ? providers : nothing;
  }

  render(): TemplateResult {
    let l = this.localize;

    return html`
      <wa-card class="card">
        <form class="wa-stack" @submit=${this.onSubmit}>
          <h2 class="wa-heading-l">${msg('Create account')}</h2>

          <p class="hint">
            ${msg('Create your account with email and password.')}
            ${msg('We’ll ask you to confirm your email after registration.')}
          </p>

          ${this.error
            ? html`<div class="error" role="alert">${this.error}</div>`
            : null}

          <wa-input
            name="email"
            label=${l.email}
            type="email"
            autocomplete="email"
            required
            ?disabled=${this.pending}
          ></wa-input>

          <wa-input
            name="password"
            label=${l.password}
            type="password"
            autocomplete="new-password"
            password-toggle
            required
            minlength=${String(this.passwordMinLength)}
            ?disabled=${this.pending}
          ></wa-input>

          <wa-input
            name="confirmPassword"
            label=${l.confirm}
            type="password"
            autocomplete="new-password"
            password-toggle
            required
            minlength=${String(this.passwordMinLength)}
            ?disabled=${this.pending}
          ></wa-input>

          <p class="hint">
            ${msg(
              'Use a long password. Avoid common or previously leaked passwords.'
            )}
          </p>

          <wa-button
            type="submit"
            appearance="filled"
            ?disabled=${this.pending}
          >
            ${this.pending ? msg('Creating account...') : msg('Create account')}
          </wa-button>

          ${this.renderProviders()}

          <p>
            ${msg('Already have an account?')}
            <a href="/login" @click=${this.emitShowLogin}>${msg('Sign in')}</a>
          </p>
        </form>
      </wa-card>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'rella-register': RellaRegister;
  }

  interface GlobalEventHandlersEventMap {
    'register-submit': CustomEvent<RellaRegisterSubmitDetail>;
    'provider-auth': CustomEvent<RellaProviderAuthDetail>;
    'show-login': CustomEvent<void>;
  }
}
