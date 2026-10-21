import type { CollectionGroup } from '../api/collection.ts';
import type { Unlocks } from '../api/account.ts';
import { Collection } from './Collection.tsx';
import './CollectionGrid.css';

type CollectionGridProps = {
  columns: CollectionGroup[];
  unlocks: Unlocks | undefined;
};

export function CollectionGrid({ columns, unlocks }: CollectionGridProps) {
  return (
    <div className="collection-grid">
      {columns.map((column, index) => (
        <div key={index} className="column">
          {column.map((collection) => (
            <Collection key={collection.name} collection={collection} unlocks={unlocks} />
          ))}
        </div>
      ))}
    </div>
  );
}
