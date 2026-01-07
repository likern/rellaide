export class HttpClient {
  constructor(private readonly baseUrl = '') {}

  async postJson<TResponse>(
    path: string,
    body: unknown,
    init?: RequestInit
  ): Promise<TResponse> {
    const response = await fetch(`${this.baseUrl}${path}`, {
      method: 'POST',
      headers: {
        'content-type': 'application/json',
        accept: 'application/json',
        ...(init?.headers ?? {}),
      },
      body: JSON.stringify(body),
      ...init,
    });

    if (!response.ok) {
      throw new Error(await this.readError(response));
    }

    return response.json() as Promise<TResponse>;
  }

  private async readError(response: Response): Promise<string> {
    try {
      const text = await response.text();
      return text || `HTTP ${response.status}`;
    } catch {
      return `HTTP ${response.status}`;
    }
  }
}
