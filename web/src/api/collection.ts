import { z } from 'zod';

const Achievement = z.object({
  kind: z.literal('Achievement'),
  id: z.uint32(),
  name: z.string(),
});

const Skin = z.object({
  kind: z.literal('Skin'),
  id: z.uint32(),
  name: z.string(),
});

const CollectionItem = z.discriminatedUnion('kind', [
  Achievement,
  Skin,
]);
export type CollectionItem = z.infer<typeof CollectionItem>;

export const CollectionDetails = z.object({
  name: z.string(),
  items: z.array(CollectionItem),
});
export type CollectionDetails = z.infer<typeof CollectionDetails>;

export const CollectionGroup = z.array(CollectionDetails);
export type CollectionGroup = z.infer<typeof CollectionGroup>;
