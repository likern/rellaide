import '@awesome.me/webawesome/dist/styles/webawesome.css';
import '@rellabs/ui';

import {LoginController} from '@rellabs/frontend-core';
import {HttpClient, LoginHttpGateway} from '@rellabs/platform-http';
import type {RellaLoginSubmitDetail} from '@rellabs/ui';

const http = new HttpClient('/api');
const gateway = new LoginHttpGateway(http, '/auth');
const controller = new LoginController(gateway);

const login = document.createElement('rella-login') as any;
document.body.append(login);

controller.subscribe((state) => {
  login.pending = state.pending;
  login.error = state.error;
});

login.addEventListener(
  'login-submit',
  async (event: CustomEvent<RellaLoginSubmitDetail>) => {
    await controller.submit({
      email: event.detail.email,
      password: event.detail.password,
    });
  }
);
