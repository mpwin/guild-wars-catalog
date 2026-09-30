import { useEffect, useState } from 'react';
import { useParams } from 'react-router';

import { Collection } from './Collection.tsx';
import './MapPage.css';

export function MapPage() {
  const [data, setData] = useState<MapData>();
  const { mapSlug } = useParams();

  useEffect(() => {
    fetch(`/api/maps/${mapSlug}`)
      .then(response => response.json() as Promise<MapData>)
      .then(data => setData(data));
  }, [mapSlug]);

  if (!data) return <div>Loading...</div>;

  return (
    <div className="map-page">
      <h2>{data.name}</h2>
      {data.collections.map((collection) => (
        <Collection key={collection.name} collection={collection} />
      ))}
    </div>
  );
}

type MapData = {
  name: string;
  slug: string;
  collections: CollectionData[];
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
