import { useEffect, useState } from 'react';
import { useParams } from 'react-router';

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
    </div>
  );
}

type ReleaseData = {
  name: string;
  slug: string;
  maps: MapData[];
};

type MapData = {
  name: string;
  slug: string;
};
