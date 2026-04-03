import type {RegisterInput, RegisterResult} from './register-types.js';

export interface RegisterGateway {
  register(input: RegisterInput): Promise<RegisterResult>;
}
