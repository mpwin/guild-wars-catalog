export type CollectionGroup = CollectionDetails[];

export type CollectionDetails = {
  name: string;
  items: CollectionItem[];
};

type CollectionItem =
  | Achievement
  | Skin;

type Achievement = {
  kind: "Achievement";
  id: number;
  name: string;
};

type Skin = {
  kind: "Skin";
  id: number;
  name: string;
};
