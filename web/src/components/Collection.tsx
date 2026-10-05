import type { CollectionDetails } from '../api/collection.ts';
import './Collection.css';

type CollectionProps = {
  collection: CollectionDetails;
};

export function Collection({ collection }: CollectionProps) {
  return (
    <section className="collection">
      <h3>{collection.name}</h3>
      <ul>
        {collection.items.map((item) => (
          <li key={`${item.kind}-${item.id}`}>{item.name}</li>
        ))}
      </ul>
    </section>
  );
}
