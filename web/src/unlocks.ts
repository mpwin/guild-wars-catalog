import { skipToken, useQuery } from '@tanstack/react-query';

import { fetchAccount } from './api/account.ts';

export function useAccount(apiKey: string | null) {
  return useQuery({
    queryKey: ['account', apiKey],
    queryFn: apiKey ? () => fetchAccount(apiKey) : skipToken,
    staleTime: 5 * 60 * 1000, // 5 minutes in milliseconds
  });
}
