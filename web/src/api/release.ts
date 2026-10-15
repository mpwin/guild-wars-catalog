import { z } from 'zod';

import { MapSummary } from './map.ts';
import { CollectionGroup } from './collection.ts';

export const ReleaseSummary = z.object({
  name: z.string(),
  slug: z.string(),
  maps: z.array(MapSummary),
});
export type ReleaseSummary = z.infer<typeof ReleaseSummary>;

export const ReleaseDetails = z.object({
  name: z.string(),
  slug: z.string(),
  maps: z.array(MapSummary),
  collections: z.array(CollectionGroup),
});
export type ReleaseDetails = z.infer<typeof ReleaseDetails>;
