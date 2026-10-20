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

export function fetchUnlocks(apiKey: string): Promise<Unlocks> {
  return getJson('/api/account/unlocks', Unlocks, {
    headers: { Authorization: `Bearer ${apiKey}` },
  });
}
