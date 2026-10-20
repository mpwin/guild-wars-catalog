import { skipToken, useQuery } from '@tanstack/react-query';

import { fetchUnlocks } from './api/account.ts';

export function useUnlocks(apiKey: string | null) {
  return useQuery({
    queryKey: ['unlocks', apiKey],
    queryFn: apiKey ? () => fetchUnlocks(apiKey) : skipToken,
    staleTime: 5 * 60 * 1000, // 5 minutes in milliseconds
  });
}
