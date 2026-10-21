import type { CollectionDetails, CollectionItem } from '../api/collection.ts';
import type { Unlocks } from '../api/account.ts';
import './Collection.css';

type CollectionProps = {
  collection: CollectionDetails;
  unlocks: Unlocks | undefined;
};

export function Collection({ collection, unlocks }: CollectionProps) {
  return (
    <section className="collection">
      <h3>{collection.name}</h3>
      <ul>
        {collection.items.map((item) => (
          <li key={`${item.kind}-${item.id}`} className={unlockStatus(item, unlocks)}>
            {item.name}
          </li>
        ))}
      </ul>
    </section>
  );
}

type UnlockStatus = 'none' | 'locked' | 'unlocked';

function unlockStatus(item: CollectionItem, unlocks: Unlocks | undefined): UnlockStatus {
  if (!unlocks) return 'none';

  switch (item.kind) {
    case 'Achievement':
      return unlocks.achievements.has(item.id) ? 'unlocked' : 'locked';
    case 'Skin':
      return unlocks.skins.has(item.id) ? 'unlocked' : 'locked';
  }
}
