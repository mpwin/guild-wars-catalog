import { useEffect, useState } from 'react';
import { useParams } from 'react-router';

import { MapDetails } from '../api/map.ts';
import { CollectionGrid } from './CollectionGrid.tsx';
import './MapPage.css';

export function MapPage() {
  const [data, setData] = useState<MapDetails>();
  const { mapSlug } = useParams();

  useEffect(() => {
    fetch(`/api/maps/${mapSlug}`)
      .then(response => response.json())
      .then(json => setData(MapDetails.parse(json)));
  }, [mapSlug]);

  if (!data) return <div>Loading...</div>;

  return (
    <div className="map-page">
      <div className="header">
        <h2>{data.name}</h2>
      </div>
      <CollectionGrid columns={data.collections} />
    </div>
  );
}
