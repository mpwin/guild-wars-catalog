import type { CollectionGroup } from '../api/collection.ts';
import { Collection } from './Collection.tsx';
import './CollectionGrid.css';

type CollectionGridProps = {
  columns: CollectionGroup[];
};

export function CollectionGrid({ columns }: CollectionGridProps) {
  return (
    <div className="collection-grid">
      {columns.map((column, index) => (
        <div key={index} className="column">
          {column.map((collection) => (
            <Collection key={collection.name} collection={collection} />
          ))}
        </div>
      ))}
    </div>
  );
}
