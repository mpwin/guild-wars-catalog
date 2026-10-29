import type { CollectionDetails, CollectionItem, SkinDetails } from '../api/collection.ts';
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
            <HoverBox content={<ItemDetails item={item} />}>{item.name}</HoverBox>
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

type ItemDetailsProps = {
  item: CollectionItem;
};

function ItemDetails({ item }: ItemDetailsProps) {
  switch (item.kind) {
    case 'Achievement':
      return (
        <div className="item-details">
          <div className="item-kind">{item.kind}</div>
          <div>{item.name}</div>
          <div className="item-description">{item.requirement}</div>
        </div>
      );
    case 'Skin':
      return (
        <div className="item-details">
          <div className="item-kind">{item.kind}</div>
          <div>{item.name}</div>
          <div className="item-description">{skinDescription(item.details)}</div>
        </div>
      );
  }
}

function skinDescription(details: SkinDetails): string {
  switch (details.kind) {
    case 'Weapon': return `${details.kind}, ${details.weapon}`;
    case 'Armor': return `${details.slot} ${details.kind}, ${details.weight}`;
    case 'Back': return details.kind;
  }
}
