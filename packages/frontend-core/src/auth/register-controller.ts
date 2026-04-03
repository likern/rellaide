import type {RegisterGateway} from './register-port.js';
import type {RegisterInput, RegisterState} from './register-types.js';

type RegisterListener = (state: RegisterState) => void;

export class RegisterController {
  private state: RegisterState = {
    step: 'form',
    pending: false,
    error: '',
    result: null,
  };

  private readonly listeners = new Set<RegisterListener>();

  constructor(
    private readonly gateway: RegisterGateway,
    private readonly passwordMinLength = 15
  ) {}

  subscribe(listener: RegisterListener): () => void {
    this.listeners.add(listener);
    listener(this.state);

    return () => {
      this.listeners.delete(listener);
    };
  }

  async submit(input: {
    email: string;
    password: string;
    confirmPassword: string;
  }): Promise<void> {
    const email = input.email.trim();
    const password = input.password;
    const confirmPassword = input.confirmPassword;

    if (!email) {
      this.setState({error: 'Enter your email.'});
      return;
    }

    if (!password) {
      this.setState({error: 'Enter your password.'});
      return;
    }

    if (password.length < this.passwordMinLength) {
      this.setState({
        error: `Use at least ${this.passwordMinLength} characters.`,
      });
      return;
    }

    if (password !== confirmPassword) {
      this.setState({error: 'Passwords do not match.'});
      return;
    }

    this.setState({
      pending: true,
      error: '',
    });

    try {
      const result = await this.gateway.register({
        email,
        password,
      });

      this.setState({
        step: 'verify-email-pending',
        pending: false,
        error: '',
        result,
      });
    } catch (error) {
      this.setState({
        pending: false,
        error:
          error instanceof Error
            ? error.message
            : 'Unable to create the account right now.',
      });
    }
  }

  backToForm(): void {
    this.setState({
      step: 'form',
      pending: false,
      error: '',
      result: null,
    });
  }

  private setState(patch: Partial<RegisterState>): void {
    this.state = {
      ...this.state,
      ...patch,
    };

    for (const listener of this.listeners) {
      listener(this.state);
    }
  }
}
