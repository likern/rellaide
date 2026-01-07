import type {LoginInput, SessionInfo} from '@rellabs/frontend-core';
import {LoginGateway} from '@rellabs/frontend-core';

import {HttpClient} from '../http/http-client.js';

export class LoginHttpGateway implements LoginGateway {
  constructor(
    private readonly http: HttpClient,
    private readonly authBasePath = '/auth'
  ) {}

  async login(input: LoginInput): Promise<SessionInfo> {
    return this.http.postJson<SessionInfo>(`${this.authBasePath}/login`, input);
  }
}
