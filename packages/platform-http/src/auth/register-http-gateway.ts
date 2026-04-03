import type {
  RegisterGateway,
  RegisterInput,
  RegisterResult,
} from '@rellabs/frontend-core';

import {HttpClient} from '../http/http-client';

export class RegisterHttpGateway implements RegisterGateway {
  constructor(
    private readonly http: HttpClient,
    private readonly authBasePath = '/auth'
  ) {}

  async register(input: RegisterInput): Promise<RegisterResult> {
    return this.http.postJson<RegisterResult>(
      `${this.authBasePath}/register`,
      input
    );
  }
}
