import { useOutletContext } from 'react-router';

export type ApiKeyContext = { apiKey: string | null };

export function useApiKey() {
  return useOutletContext<ApiKeyContext>();
}
