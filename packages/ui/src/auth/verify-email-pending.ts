import {LitElement, html, css, unsafeCSS} from 'lit';
import {customElement, property} from 'lit/decorators.js';
import type {TemplateResult} from 'lit';

// @ts-ignore
import utils from '@awesome.me/webawesome/dist/styles/utilities.css?inline';

import '@awesome.me/webawesome/dist/components/button/button.js';
import '@awesome.me/webawesome/dist/components/card/card.js';
import '@awesome.me/webawesome/dist/components/input/input.js';

@customElement('rella-verify-email-pending')
export class RellaVerifyEmailPending extends LitElement {
  @property({type: String, attribute: 'masked-email'})
  private accessor maskedEmail = '';

  @property({type: String})
  private accessor delivery: 'email_link' | 'email_code' = 'email_link';

  @property({type: Boolean, attribute: 'resend-pending'})
  private accessor resendPending = false;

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

      .hint {
        margin: 0;
        color: #5f6773;
        font-size: 0.95rem;
      }
    `,
  ];

  private resend() {
    this.dispatchEvent(
      new CustomEvent('resend-verification', {
        bubbles: true,
        composed: true,
      })
    );
  }

  private changeEmail() {
    this.dispatchEvent(
      new CustomEvent('change-email', {
        bubbles: true,
        composed: true,
      })
    );
  }

  render(): TemplateResult {
    return html`
      <wa-card class="card">
        <div class="wa-stack">
          <h2 class="wa-heading-l">Check your email</h2>

          <p class="hint">
            We sent a confirmation
            ${this.delivery === 'email_code' ? 'code' : 'link'} to
            <strong>${this.maskedEmail}</strong>.
          </p>

          <p class="hint">
            After confirmation, you’ll be able to continue signing in.
          </p>

          <wa-button
            appearance="outlined"
            ?disabled=${this.resendPending}
            @click=${this.resend}
          >
            ${this.resendPending ? 'Resending...' : 'Resend email'}
          </wa-button>

          <wa-button appearance="text" @click=${this.changeEmail}>
            Change email
          </wa-button>
        </div>
      </wa-card>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'rella-verify-email-pending': RellaVerifyEmailPending;
  }

  interface GlobalEventHandlersEventMap {
    'resend-verification': CustomEvent<void>;
    'change-email': CustomEvent<void>;
  }
}
