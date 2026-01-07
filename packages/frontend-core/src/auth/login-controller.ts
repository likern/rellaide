import type {LoginGateway} from './port';
import type {LoginInput, LoginState} from './types';

type LoginListener = (state: LoginState) => void;

export class LoginController {
  private state: LoginState = {
    pending: false,
    error: '',
    session: null,
  };

  private readonly listeners = new Set<LoginListener>();

  constructor(private readonly gateway: LoginGateway) {}

  getSnapshot(): LoginState {
    return this.state;
  }

  subscribe(listener: LoginListener): () => void {
    this.listeners.add(listener);
    listener(this.state);

    return () => {
      this.listeners.delete(listener);
    };
  }

  async submit(input: LoginInput): Promise<void> {
    this.setState({
      pending: true,
      error: '',
    });

    try {
      const session = await this.gateway.login(input);

      this.setState({
        pending: false,
        error: '',
        session,
      });
    } catch (error) {
      this.setState({
        pending: false,
        error: error instanceof Error ? error.message : 'Login failed',
        session: null,
      });
    }
  }

  resetError(): void {
    if (!this.state.error) return;

    this.setState({
      error: '',
    });
  }

  private setState(patch: Partial<LoginState>): void {
    this.state = {
      ...this.state,
      ...patch,
    };

    for (const listener of this.listeners) {
      listener(this.state);
    }
  }
}
