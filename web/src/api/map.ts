import { z } from 'zod';

import { CollectionGroup } from './collection.ts';
import { getJson } from './fetch.ts';

export const MapSummary = z.object({
  name: z.string(),
  slug: z.string(),
});
export type MapSummary = z.infer<typeof MapSummary>;

export const MapDetails = z.object({
  name: z.string(),
  slug: z.string(),
  collections: z.array(CollectionGroup),
});
export type MapDetails = z.infer<typeof MapDetails>;

export function fetchMap(slug: string): Promise<MapDetails> {
  return getJson(`/api/maps/${slug}`, MapDetails);
}
