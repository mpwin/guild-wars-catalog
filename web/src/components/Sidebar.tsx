import { Link } from 'react-router';
import { useQuery } from '@tanstack/react-query';

import { fetchReleases } from '../api/release.ts';
import './Sidebar.css';

export function Sidebar() {
  const { isPending, error, data } = useQuery({
    queryKey: ['releases'],
    queryFn: () => fetchReleases(),
  });

  if (isPending) return <div>Loading...</div>;
  if (error) return <div className="error">Error: {error.message}</div>;

  return (
    <nav className="sidebar">
      {data.map((release) => (
        <ul key={release.slug}>
          <li className="release">
            <Link to={`${release.slug}`}>{release.name}</Link>
          </li>
          {release.maps.map((map) => (
            <li key={map.slug} className="map">
              <Link to={`${release.slug}/${map.slug}`}>{map.name}</Link>
            </li>
          ))}
        </ul>
      ))}
    </nav>
  );
}
