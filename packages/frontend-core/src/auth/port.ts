import type {LoginInput, SessionInfo} from './types';

export interface LoginGateway {
  login(input: LoginInput): Promise<SessionInfo>;
}
