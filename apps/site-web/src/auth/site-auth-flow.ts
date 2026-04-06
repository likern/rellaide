import {LitElement, css, html, nothing} from 'lit';
import {customElement, state} from 'lit/decorators.js';

import '@rellabs/ui';

import {RegisterController} from '@rellabs/frontend-core';
import {HttpClient, RegisterHttpGateway} from '@rellabs/platform-http';
import type {
  RellaRegisterSubmitDetail,
  RellaProviderAuthDetail,
} from '@rellabs/ui';

@customElement('site-auth-flow')
export class SiteRegisterFlow extends LitElement {
  @state()
  private accessor step: 'form' | 'verify-email-pending' = 'form';

  @state()
  private accessor pending = false;

  @state()
  private accessor error = '';

  @state()
  private accessor maskedEmail = '';

  @state()
  private accessor delivery: 'email_link' | 'email_code' = 'email_link';

  @state()
  private accessor resendPending = false;

  private readonly controller = new RegisterController(
    new RegisterHttpGateway(new HttpClient('/api'), '/auth'),
    15
  );

  private unsubscribe: (() => void) | null = null;

  static styles = css`
    :host {
      display: block;
    }

    .container {
      display: block;
    }
  `;

  connectedCallback(): void {
    super.connectedCallback();

    this.unsubscribe = this.controller.subscribe((state) => {
      this.step = state.step;
      this.pending = state.pending;
      this.error = state.error;

      if (state.result) {
        this.maskedEmail = state.result.maskedEmail;
        this.delivery = state.result.delivery;
      }
    });
  }

  disconnectedCallback(): void {
    this.unsubscribe?.();
    this.unsubscribe = null;
    super.disconnectedCallback();
  }

  private async handleRegisterSubmit(
    event: CustomEvent<RellaRegisterSubmitDetail>
  ): Promise<void> {
    await this.controller.submit({
      email: event.detail.email,
      password: event.detail.password,
      confirmPassword: event.detail.confirmPassword,
    });
  }

  private handleProviderAuth(
    event: CustomEvent<RellaProviderAuthDetail>
  ): void {
    console.warn('provider-auth temporarily disabled', event.detail.provider);
  }

  private handleShowLogin(): void {
    console.warn('show-login is not wired in the current register-first slice');
  }

  private handleChangeEmail(): void {
    this.controller.backToForm();
  }

  private handleResendVerification(): void {
    console.warn('resend-verification is not wired yet');
  }

  private renderRegister() {
    return html`
      <rella-register
        .pending=${this.pending}
        .error=${this.error}
        .passwordMinLength=${15}
        .providersEnabled=${false}
        @register-submit=${this.handleRegisterSubmit}
        @provider-auth=${this.handleProviderAuth}
        @show-login=${this.handleShowLogin}
      ></rella-register>
    `;
  }

  private renderVerifyEmailPending() {
    return html`
      <rella-verify-email-pending
        .maskedEmail=${this.maskedEmail}
        .delivery=${this.delivery}
        .resendPending=${this.resendPending}
        @change-email=${this.handleChangeEmail}
        @resend-verification=${this.handleResendVerification}
      ></rella-verify-email-pending>
    `;
  }

  render() {
    return html`
      <section class="container">
        ${this.step === 'form'
          ? this.renderRegister()
          : this.step === 'verify-email-pending'
            ? this.renderVerifyEmailPending()
            : nothing}
      </section>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'site-auth-flow': SiteRegisterFlow;
  }
}
