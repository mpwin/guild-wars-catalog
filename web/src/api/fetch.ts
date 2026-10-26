import { z } from 'zod';

export async function getJson<T>(
  url: string,
  schema: z.ZodType<T>,
  init?: RequestInit,
): Promise<T> {
  const response = await fetch(url, init);
  if (!response.ok) throw new HttpError(response);
  return schema.parse(await response.json());
}

export class HttpError extends Error {
  readonly status: number;

  constructor(response: Response) {
    super(`${response.status} ${response.statusText}`);
    this.name = 'HttpError';
    this.status = response.status;
  }
}
