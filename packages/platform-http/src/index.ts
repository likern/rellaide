import type {
  AuthPort,
  LoginInput,
  RegisterInput,
  UserSession,
} from '@rellabs/frontend-core';

export * from './auth';
export * from './http';

export function makeHttpAuthPort(opts: {baseUrl: string}): AuthPort {
  const baseUrl = opts.baseUrl;

  return {
    async register(input: RegisterInput): Promise<UserSession> {
      const res = await fetch(`${baseUrl}/auth/register`, {
        method: 'POST',
        headers: {'content-type': 'application/json'},
        body: JSON.stringify(input),
        credentials: 'include',
      });
      if (!res.ok) throw new Error('register failed');
      return res.json();
    },

    async login(input: LoginInput): Promise<UserSession> {
      const res = await fetch(`${baseUrl}/auth/login`, {
        method: 'POST',
        headers: {'content-type': 'application/json'},
        body: JSON.stringify(input),
        credentials: 'include',
      });
      if (!res.ok) throw new Error('login failed');
      return res.json();
    },

    async logout(): Promise<void> {
      await fetch(`${baseUrl}/auth/logout`, {
        method: 'POST',
        credentials: 'include',
      });
    },

    async currentSession(): Promise<UserSession | null> {
      const res = await fetch(`${baseUrl}/auth/session`, {
        credentials: 'include',
      });
      if (res.status === 401) return null;
      if (!res.ok) throw new Error('session failed');
      return res.json();
    },
  };
}
