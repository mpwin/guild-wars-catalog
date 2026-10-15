import { useEffect, useState } from 'react';
import { Link } from 'react-router';

import { fetchReleases, type ReleaseSummary } from '../api/release.ts';
import './Sidebar.css';

export function Sidebar() {
  const [navData, setNavData] = useState<ReleaseSummary[]>([]);

  useEffect(() => {
    fetchReleases().then(setNavData);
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
