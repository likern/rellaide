// packages/platform-tauri/src/auth-client.ts
import { invoke } from '@tauri-apps/api/core';
import type {
  AuthPort,
  LoginInput,
  RegisterInput,
  UserSession,
} from '@rellabs/web-core';

export function makeTauriAuthPort(): AuthPort {
  return {
    register(input: RegisterInput) {
      return invoke<UserSession>('register_user', { input });
    },
    login(input: LoginInput) {
      return invoke<UserSession>('login_user', { input });
    },
    logout() {
      return invoke<void>('logout_user');
    },
    currentSession() {
      return invoke<UserSession | null>('current_session');
    },
  };
}
