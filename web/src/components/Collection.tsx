import type { CollectionDetails } from '../api/collection.ts';

type CollectionProps = {
  collection: CollectionDetails;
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
