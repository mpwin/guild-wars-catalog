import { useEffect, useState } from 'react';
import { useParams } from 'react-router';

import { Collection } from './Collection.tsx';
import './ReleasePage.css';

export function ReleasePage() {
  const [data, setData] = useState<ReleaseData>();
  const { releaseSlug } = useParams();

  useEffect(() => {
    fetch(`/api/releases/${releaseSlug}`)
      .then(response => response.json() as Promise<ReleaseData>)
      .then(data => setData(data));
  }, [releaseSlug]);

  if (!data) return <div>Loading...</div>;

  return (
    <div className="release-page">
      <h2>{data.name}</h2>
      {data.maps.map((map_data) => (
        <div key={map_data.slug} className="map-data">
          {map_data.name}
        </div>
      ))}
      {data.collections.map((collection) => (
        <Collection key={collection.name} collection={collection} />
      ))}
    </div>
  );
}

type ReleaseData = {
  name: string;
  slug: string;
  maps: MapData[];
  collections: CollectionData[];
};

type MapData = {
  name: string;
  slug: string;
};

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
