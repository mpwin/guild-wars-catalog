import { useQuery } from '@tanstack/react-query';

import { useAccount } from '../useAccount.ts';
import { useApiKey } from '../useApiKey.ts';
import { useRequiredParam } from '../useRequiredParam.ts';
import { fetchMap } from '../api/map.ts';
import { CollectionGrid } from './CollectionGrid.tsx';
import './MapPage.css';

export function MapPage() {
  const mapSlug = useRequiredParam('mapSlug');
  const { isPending, error, data } = useQuery({
    queryKey: ['maps', mapSlug],
    queryFn: () => fetchMap(mapSlug),
  });

  const { apiKey } = useApiKey();
  const unlocks = useAccount(apiKey).data?.unlocks;

  if (isPending) return <div>Loading...</div>;
  if (error) return <div className="error">Error: {error.message}</div>;

  return (
    <div className="map-page">
      <div className="header">
        <h2>{data.name}</h2>
      </div>
      <CollectionGrid columns={data.collections} unlocks={unlocks} />
    </div>
  );
}
