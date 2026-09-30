import { useEffect, useState } from 'react';
import { useParams } from 'react-router';

import type { ReleaseDetails } from '../api/release.ts';
import { Collection } from './Collection.tsx';
import './ReleasePage.css';

export function ReleasePage() {
  const [data, setData] = useState<ReleaseDetails>();
  const { releaseSlug } = useParams();

  useEffect(() => {
    fetch(`/api/releases/${releaseSlug}`)
      .then(response => response.json() as Promise<ReleaseDetails>)
      .then(data => setData(data));
  }, [releaseSlug]);

  if (!data) return <div>Loading...</div>;

  return (
    <div className="release-page">
      <h2>{data.name}</h2>
      {data.maps.map((map) => (
        <div key={map.slug} className="map">
          {map.name}
        </div>
      ))}
      {data.collections.map((collection) => (
        <Collection key={collection.name} collection={collection} />
      ))}
    </div>
  );
}
