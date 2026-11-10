import { z } from 'zod';

const Achievement = z.object({
  kind: z.literal('Achievement'),
  id: z.uint32(),
  name: z.string(),
  requirement: z.string(),
});

const Mini = z.object({
  kind: z.literal('Mini'),
  id: z.uint32(),
  name: z.string(),
});

const Recipe = z.object({
  kind: z.literal('Recipe'),
  id: z.uint32(),
  name: z.string(),
});

const SkinDetails = z.discriminatedUnion('kind', [
  z.object({
    kind: z.literal('Weapon'),
    weapon: z.string(),
  }),
  z.object({
    kind: z.literal('Armor'),
    slot: z.string(),
    weight: z.string(),
  }),
  z.object({
    kind: z.literal('Back'),
  }),
]);
export type SkinDetails = z.infer<typeof SkinDetails>;

const Skin = z.object({
  kind: z.literal('Skin'),
  id: z.uint32(),
  name: z.string(),
  details: SkinDetails,
});

const CollectionItem = z.discriminatedUnion('kind', [
  Achievement,
  Mini,
  Recipe,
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
