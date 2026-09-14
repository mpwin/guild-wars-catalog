export function Sidebar() {
  return (
    <nav>
      {releases.map((release) => (
        <ul key={release.slug}>
          <li>{release.name}</li>
          {release.maps.map((map) => (
            <li key={map.slug}>{map.name}</li>
          ))}
        </ul>
      ))}
    </nav>
  )
}

type Release = {
  name: string
  slug: string
  maps: Map[]
}

type Map = {
  name: string
  slug: string
}

const releases: Release[] = [
  {
    name: "Heart of Thorns",
    slug: "heart-of-thorns",
    maps: [
      { name: "Verdant Brink", slug: "verdant-brink" },
      { name: "Auric Basin", slug: "auric-basin" },
      { name: "Tangled Depths", slug: "tangled-depths" },
      { name: "Dragon's Stand", slug: "dragons-stand" },
    ],
  },
]
