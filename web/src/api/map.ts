import type { CollectionDetails } from './collection.ts';

export type MapSummary = {
  name: string;
  slug: string;
};

export type MapDetails = {
  name: string;
  slug: string;
  collections: CollectionDetails[];
};
