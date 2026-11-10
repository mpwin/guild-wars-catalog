import { z } from 'zod';

import { getJson } from './fetch.ts';

export const UnlockedIds = z.discriminatedUnion('status', [
  z.object({
    status: z.literal('Available'),
    ids: z.array(z.uint32()).transform((ids) => new Set(ids)),
  }),
  z.object({
    status: z.literal('MissingPermission'),
    permission: z.string(),
  }),
]);
export type UnlockedIds = z.infer<typeof UnlockedIds>;

export const Unlocks = z.object({
  achievements: UnlockedIds,
  minis: UnlockedIds,
  recipes: UnlockedIds,
  skins: UnlockedIds,
});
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
