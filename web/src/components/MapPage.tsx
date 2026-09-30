import { useEffect, useState } from 'react';
import { useParams } from 'react-router';

import type { MapDetails } from '../api/map.ts';
import { Collection } from './Collection.tsx';
import './MapPage.css';

export function MapPage() {
  const [data, setData] = useState<MapDetails>();
  const { mapSlug } = useParams();

  useEffect(() => {
    fetch(`/api/maps/${mapSlug}`)
      .then(response => response.json() as Promise<MapDetails>)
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
