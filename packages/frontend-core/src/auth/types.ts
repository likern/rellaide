export interface LoginInput {
  email: string;
  password: string;
}

export interface SessionInfo {
  userId: string;
  email: string;
  displayName: string;
}

export interface LoginState {
  pending: boolean;
  error: string;
  session: SessionInfo | null;
}
