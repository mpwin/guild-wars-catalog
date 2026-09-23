import { useEffect, useState } from 'react';
import { useParams } from 'react-router';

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
    </div>
  );
}

type MapData = {
  name: string;
  slug: string;
};
