import { useQuery } from '@tanstack/react-query';

import { useRequiredParam } from '../useRequiredParam.ts';
import { fetchRelease } from '../api/release.ts';
import { CollectionGrid } from './CollectionGrid.tsx';
import './ReleasePage.css';

export function ReleasePage() {
  const releaseSlug = useRequiredParam('releaseSlug');
  const { isPending, error, data } = useQuery({
    queryKey: ['releases', releaseSlug],
    queryFn: () => fetchRelease(releaseSlug),
  });

  if (isPending) return <div>Loading...</div>;
  if (error) return <div>Error: {error.message}</div>;

  return (
    <div className="release-page">
      <div className="header">
        <h2>{data.name}</h2>
      </div>
      <CollectionGrid columns={data.collections} />
    </div>
  );
}
