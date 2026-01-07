import {LitElement, html, css, unsafeCSS} from 'lit';
import {customElement, state} from 'lit/decorators.js';
import type {TemplateResult} from 'lit';

import '@awesome.me/webawesome/dist/components/button/button.js';
import '@awesome.me/webawesome/dist/components/icon/icon.js';
import '@awesome.me/webawesome/dist/components/popover/popover.js';
import '@awesome.me/webawesome/dist/components/input/input.js';
import '@awesome.me/webawesome/dist/components/textarea/textarea.js';
import '@awesome.me/webawesome/dist/components/card/card.js';

// @ts-ignore
import utils from '@awesome.me/webawesome/dist/styles/utilities.css?inline';

@customElement('rella-login')
export class RellaLogin extends LitElement {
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

  @state()
  private accessor open = false;

  render(): TemplateResult {
    return html`
      <wa-card class="my-wa-card">
        <div class="wa-stack">
          <h2 class="wa-heading-l">Login</h2>
          <wa-input label="Email" type="email"></wa-input>
          <wa-input label="Password" type="password"></wa-input>
          <a href="#">Having trouble signing in?</a>
          <wa-button>Sign in</wa-button>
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
          <p>Don't have an account? <a href="#">Create one</a></p>
        </div>
      </wa-card>
    `;
  }
}
