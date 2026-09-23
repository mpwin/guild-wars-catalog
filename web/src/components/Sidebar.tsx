import { useEffect, useState } from 'react';
import { Link } from 'react-router';

import './Sidebar.css';

export function Sidebar() {
  const [navData, setNavData] = useState<ReleaseSummary[]>([]);

  useEffect(() => {
    fetch('/api/releases')
      .then(response => response.json() as Promise<ReleaseSummary[]>)
      .then(data => setNavData(data));
  }, []);

  return (
    <nav className="sidebar">
      {navData.map((release) => (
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

type ReleaseSummary = {
  name: string,
  slug: string,
  maps: MapSummary[],
};

type MapSummary = {
  name: string,
  slug: string,
};
