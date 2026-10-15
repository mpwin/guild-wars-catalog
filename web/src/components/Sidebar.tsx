import { useEffect, useState } from 'react';
import { Link } from 'react-router';

import { ReleaseSummary } from '../api/release.ts';
import './Sidebar.css';

export function Sidebar() {
  const [navData, setNavData] = useState<ReleaseSummary[]>([]);

  useEffect(() => {
    fetch('/api/releases')
      .then(response => response.json())
      .then(json => setNavData(ReleaseSummary.array().parse(json)));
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
