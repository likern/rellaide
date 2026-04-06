import '@awesome.me/webawesome/dist/styles/webawesome.css';
import '@rellabs/ui';
import {RegisterController} from '@rellabs/frontend-core';
import {HttpClient, RegisterHttpGateway} from '@rellabs/platform-http';
import type {
  RellaRegisterSubmitDetail,
  RellaProviderAuthDetail,
} from '@rellabs/ui';
import {bootstrapLocale} from './bootstrap';

async function main() {
  await bootstrapLocale();

  // Register new user auth flow
  const http = new HttpClient('/api');
  const gateway = new RegisterHttpGateway(http, '/auth');
  const controller = new RegisterController(gateway, 15);

  const root = document.createElement('main');
  document.body.append(root);

  const register = document.createElement('rella-register') as any;
  const verifyPending = document.createElement(
    'rella-verify-email-pending'
  ) as any;

  root.append(register);

  controller.subscribe((state) => {
    if (state.step === 'form') {
      if (!root.contains(register)) {
        root.replaceChildren(register);
      }

      register.pending = state.pending;
      register.error = state.error;
      register.passwordMinLength = 15;
      return;
    }

    if (state.step === 'verify-email-pending' && state.result) {
      verifyPending.maskedEmail = state.result.maskedEmail;
      verifyPending.delivery = state.result.delivery;

      if (!root.contains(verifyPending)) {
        root.replaceChildren(verifyPending);
      }
    }
  });

  register.addEventListener(
    'register-submit',
    async (event: CustomEvent<RellaRegisterSubmitDetail>) => {
      await controller.submit({
        email: event.detail.email,
        password: event.detail.password,
        confirmPassword: event.detail.confirmPassword,
      });
    }
  );

  register.addEventListener(
    'provider-auth',
    (event: CustomEvent<RellaProviderAuthDetail>) => {
      console.log('provider-auth start', event.detail.provider);
      // Later:
      // window.location.href = `/api/auth/provider/${event.detail.provider}/start`;
    }
  );

  register.addEventListener('show-login', () => {
    console.log('go to login page');
    // Later:
    // router.navigate('/login')
  });

  verifyPending.addEventListener('change-email', () => {
    controller.backToForm();
  });

  verifyPending.addEventListener('resend-verification', () => {
    console.log('resend verification');
    // Later:
    // call resend endpoint
  });
}

void main();
