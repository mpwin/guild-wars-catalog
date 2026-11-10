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

CREATE TABLE achievements (
    PRIMARY KEY (id),
    id           BIGINT  NOT NULL,
    name         TEXT    NOT NULL,
    description  TEXT,
    requirement  TEXT
);

CREATE TABLE minis (
    PRIMARY KEY (id),
    id   BIGINT NOT NULL,
    name TEXT   NOT NULL
);

CREATE TABLE recipes (
    PRIMARY KEY (id),
    id   BIGINT NOT NULL,
    name TEXT   NOT NULL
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

CREATE TABLE collections (
    PRIMARY KEY (id),
    id           BIGINT GENERATED ALWAYS AS IDENTITY,
    name         TEXT   NOT NULL,
    group_number INTEGER NOT NULL,
    owner_kind   TEXT   NOT NULL,
                 CONSTRAINT owner_kind_valid
                 CHECK(owner_kind IN ('Release', 'Map')),
    release_slug TEXT   REFERENCES releases (slug),
    map_slug     TEXT   REFERENCES maps (slug),
                 CONSTRAINT owner_slug_match
                 CHECK(CASE owner_kind
                       WHEN 'Release' THEN release_slug IS NOT NULL
                                       AND map_slug     IS NULL
                       WHEN 'Map'     THEN release_slug IS NULL
                                       AND map_slug     IS NOT NULL
                       END)
);

CREATE TABLE collection_items (
    PRIMARY KEY (collection_id, position),
    collection_id   BIGINT  NOT NULL
                    REFERENCES collections (id)
                    ON DELETE CASCADE,
    position        INTEGER NOT NULL,
    kind            TEXT    NOT NULL,
                    CONSTRAINT kind_valid
                    CHECK(kind IN ('Achievement', 'Mini', 'Recipe', 'Skin')),
    achievement_id  BIGINT REFERENCES achievements (id),
    mini_id         BIGINT REFERENCES minis (id),
    recipe_id       BIGINT REFERENCES recipes (id),
    skin_id         BIGINT REFERENCES skins (id),
                    CONSTRAINT kind_details_match
                    CHECK(CASE kind
                          WHEN 'Achievement' THEN achievement_id IS NOT NULL
                          WHEN 'Mini'        THEN mini_id        IS NOT NULL
                          WHEN 'Recipe'      THEN recipe_id      IS NOT NULL
                          WHEN 'Skin'        THEN skin_id        IS NOT NULL
                          END)
);
