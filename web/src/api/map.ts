import type { CollectionGroup } from './collection.ts';

export type MapSummary = {
  name: string;
  slug: string;
};

export type MapDetails = {
  name: string;
  slug: string;
  collections: CollectionGroup[];
};
