type CollectionProps = {
  collection: CollectionData;
};

export function Collection({ collection }: CollectionProps) {
  return (
    <section>
      <h3>{collection.name}</h3>
      <ul>
        {collection.items.map((item) => (
          <li key={`${item.kind}-${item.id}`}>{item.name}</li>
        ))}
      </ul>
    </section>
  );
}

type CollectionData = {
  name: string;
  items: CollectionItem[];
};

type CollectionItem =
  | AchievementItem
  | SkinItem;

type AchievementItem = {
  kind: "Achievement";
  id: number;
  name: string;
};

type SkinItem = {
  kind: "Skin";
  id: number;
  name: string;
};
