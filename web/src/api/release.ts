import { z } from 'zod';

import { MapSummary } from './map.ts';
import { CollectionGroup } from './collection.ts';
import { getJson } from './fetch.ts';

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

export function fetchReleases(): Promise<ReleaseSummary[]> {
  return getJson('/api/releases', z.array(ReleaseSummary));
}

export function fetchRelease(slug: string): Promise<ReleaseDetails> {
  return getJson(`/api/releases/${slug}`, ReleaseDetails);
}
