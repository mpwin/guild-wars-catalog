import { z } from 'zod';

import { getJson } from './fetch.ts';

export const Unlocks = z
  .object({
    achievements: z.array(z.uint32()),
    skins: z.array(z.uint32()),
  })
  .transform(({ achievements, skins }) => ({
    achievements: new Set(achievements),
    skins: new Set(skins),
  }));
export type Unlocks = z.infer<typeof Unlocks>;

export const Account = z.object({
  name: z.string(),
  unlocks: Unlocks,
});
export type Account = z.infer<typeof Account>;

export function fetchAccount(apiKey: string): Promise<Account> {
  return getJson('/api/account', Account, {
    headers: { Authorization: `Bearer ${apiKey}` },
  });
}
