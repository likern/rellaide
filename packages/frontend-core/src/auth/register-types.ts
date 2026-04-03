export interface RegisterInput {
  email: string;
  password: string;
}

export interface RegisterResult {
  status: 'verification_required';
  delivery: 'email_link' | 'email_code';
  maskedEmail: string;
}

export interface RegisterState {
  step: 'form' | 'verify-email-pending';
  pending: boolean;
  error: string;
  result: RegisterResult | null;
}
