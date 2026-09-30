import type { MapSummary } from './map.ts';
import type { CollectionGroup } from './collection.ts';

export type ReleaseSummary = {
  name: string;
  slug: string;
  maps: MapSummary[];
};

export type ReleaseDetails = {
  name: string;
  slug: string;
  maps: MapSummary[];
  collections: CollectionGroup[];
};
