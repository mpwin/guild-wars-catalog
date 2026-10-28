import type { CollectionDetails, CollectionItem } from '../api/collection.ts';
import type { UnlockedIds, Unlocks } from '../api/account.ts';
import { HoverBox } from './HoverBox.tsx';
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
            <HoverBox content={item.name}>{item.name}</HoverBox>
          </li>
        ))}
      </ul>
    </section>
  );
}

type UnlockStatus = 'none' | 'locked' | 'unlocked' | 'unknown';

function unlockStatus(item: CollectionItem, unlocks: Unlocks | undefined): UnlockStatus {
  if (!unlocks) return 'none';

  const unlockedIds = unlockedIdsFor(item, unlocks);
  if (unlockedIds.status === 'MissingPermission') return 'unknown';
  return unlockedIds.ids.has(item.id) ? 'unlocked' : 'locked';
}

function unlockedIdsFor(item: CollectionItem, unlocks: Unlocks): UnlockedIds {
  switch (item.kind) {
    case 'Achievement':
      return unlocks.achievements;
    case 'Skin':
      return unlocks.skins;
  }
}
