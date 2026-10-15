import { useEffect, useState } from 'react';
import { useParams } from 'react-router';

import { ReleaseDetails } from '../api/release.ts';
import { CollectionGrid } from './CollectionGrid.tsx';
import './ReleasePage.css';

export function ReleasePage() {
  const [data, setData] = useState<ReleaseDetails>();
  const { releaseSlug } = useParams();

  useEffect(() => {
    fetch(`/api/releases/${releaseSlug}`)
      .then(response => response.json())
      .then(json => setData(ReleaseDetails.parse(json)));
  }, [releaseSlug]);

  if (!data) return <div>Loading...</div>;

  return (
    <div className="release-page">
      <div className="header">
        <h2>{data.name}</h2>
      </div>
      <CollectionGrid columns={data.collections} />
    </div>
  );
}
