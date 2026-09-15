import { useEffect, useState } from 'react';

export function Sidebar() {
  const [navData, setNavData] = useState<ReleaseSummary[]>([]);

  useEffect(() => {
    fetch('/api/releases')
      .then(response => response.json() as Promise<ReleaseSummary[]>)
      .then(data => setNavData(data));
  }, []);

  return (
    <nav>
      {navData.map((release) => (
        <ul key={release.slug}>
          <li>{release.name}</li>
          {release.maps.map((map) => (
            <li key={map.slug}>{map.name}</li>
          ))}
        </ul>
      ))}
    </nav>
  );
};

type ReleaseSummary = {
  name: string,
  slug: string,
  maps: MapSummary[],
};

type MapSummary = {
  name: string,
  slug: string,
};
