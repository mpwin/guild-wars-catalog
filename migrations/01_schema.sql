CREATE TABLE releases (
    PRIMARY KEY (slug),
    name     TEXT    NOT NULL,
    slug     TEXT    NOT NULL,
    position INTEGER NOT NULL,
             CONSTRAINT releases_position_unique
             UNIQUE (position)
);

CREATE TABLE maps (
    PRIMARY KEY (slug),
    name         TEXT    NOT NULL,
    slug         TEXT    NOT NULL,
    release_slug TEXT    NOT NULL
                 REFERENCES releases (slug),
    position     INTEGER NOT NULL,
                 CONSTRAINT maps_position_unique
                 UNIQUE (release_slug, position)
);

CREATE TABLE skins (
    PRIMARY KEY (id),
    id           BIGINT NOT NULL,
    name         TEXT   NOT NULL,
    kind         TEXT   NOT NULL,
                 CONSTRAINT kind_valid
                 CHECK(kind IN ('Weapon', 'Armor', 'Back')),
    weapon_kind  TEXT,
    armor_slot   TEXT,
    armor_weight TEXT,
                 CONSTRAINT kind_details_match
                 CHECK(CASE kind
                       WHEN 'Weapon' THEN weapon_kind  IS NOT NULL
                                      AND armor_slot   IS NULL
                                      AND armor_weight IS NULL
                       WHEN 'Armor'  THEN weapon_kind  IS NULL
                                      AND armor_slot   IS NOT NULL
                                      AND armor_weight IS NOT NULL
                       WHEN 'Back'   THEN weapon_kind  IS NULL
                                      AND armor_slot   IS NULL
                                      AND armor_weight IS NULL
                       END)
);
