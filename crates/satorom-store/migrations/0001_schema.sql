-- Migration 0001: the schemas, the tables and the rights of the three roles.
--
-- The runner applies it as satorom_owner, in one transaction, after it has
-- checked that the other two roles, the PostGIS extension and the owner's
-- right to create schemas in the database are there.
--
-- A migration that was applied is never edited: its checksum is recorded.

CREATE SCHEMA meta;
CREATE SCHEMA core;
CREATE SCHEMA pub;

CREATE TABLE meta.migration (
    version integer PRIMARY KEY,
    name text NOT NULL,
    checksum text NOT NULL
);

-- The records. Every table of this schema is only ever inserted into.

-- That a source exists. How it is described is what a manifest states, and
-- stands with the batch.
CREATE TABLE core.source (
    id uuid PRIMARY KEY,
    slug text NOT NULL UNIQUE,
    kind text NOT NULL
);

-- A data file as one manifest describes it.
CREATE TABLE core.batch (
    id uuid PRIMARY KEY,
    source_id uuid NOT NULL REFERENCES core.source,
    file_fingerprint text NOT NULL,
    manifest_fingerprint text NOT NULL,
    title text NOT NULL,
    publisher text NOT NULL,
    license text NOT NULL,
    attribution text NOT NULL,
    url text,
    as_of date NOT NULL,
    recorded_at timestamptz NOT NULL,
    UNIQUE (source_id, file_fingerprint, manifest_fingerprint)
);

-- One time that a batch was read in. The number is the order of readings,
-- and no clock decides it.
CREATE TABLE core.reading (
    number bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    batch_id uuid NOT NULL REFERENCES core.batch
);
CREATE INDEX reading_of_batch ON core.reading (batch_id, number);

-- The name that a batch gives to an area.
CREATE TABLE core.batch_area (
    batch_id uuid NOT NULL REFERENCES core.batch,
    code char(5) NOT NULL,
    name text NOT NULL,
    PRIMARY KEY (batch_id, code)
);

-- That a place exists, and nothing about it that could change.
CREATE TABLE core.place (
    id uuid PRIMARY KEY,
    source_id uuid NOT NULL REFERENCES core.source,
    external_id text NOT NULL,
    UNIQUE (source_id, external_id)
);

-- How a batch describes a place that it lists.
CREATE TABLE core.batch_place (
    batch_id uuid NOT NULL REFERENCES core.batch,
    place_id uuid NOT NULL REFERENCES core.place,
    kind text NOT NULL,
    name_ja text NOT NULL,
    name_kana text,
    name_en text,
    area_code char(5),
    address text,
    whereabouts text,
    position geography(Point, 4326),
    PRIMARY KEY (batch_id, place_id),
    FOREIGN KEY (batch_id, area_code) REFERENCES core.batch_area
);

CREATE TABLE core.observation (
    id uuid PRIMARY KEY,
    batch_id uuid NOT NULL,
    place_id uuid NOT NULL,
    origin_source_id uuid NOT NULL REFERENCES core.source,
    date date NOT NULL,
    date_basis text NOT NULL,
    method text NOT NULL,
    recorded_at timestamptz NOT NULL,
    FOREIGN KEY (batch_id, place_id) REFERENCES core.batch_place
);
CREATE INDEX observation_of_batch ON core.observation (batch_id);

CREATE TABLE core.observation_value (
    observation_id uuid NOT NULL REFERENCES core.observation,
    attribute text NOT NULL,
    value jsonb NOT NULL,
    PRIMARY KEY (observation_id, attribute)
);

-- A record that was set aside, and why.
CREATE TABLE core.rejection (
    batch_id uuid NOT NULL REFERENCES core.batch,
    record bigint NOT NULL,
    reason text NOT NULL,
    PRIMARY KEY (batch_id, record)
);

-- No columns and no rows: the table is there for its lock, the lock of the
-- writers.
CREATE TABLE core.writing (
    CHECK (false)
);

-- The projection: what the public may read. It is written only by the
-- publication step and can always be made again from the records.

CREATE TABLE pub.area (
    code char(5) PRIMARY KEY,
    name text NOT NULL,
    places bigint NOT NULL
);

CREATE TABLE pub.source (
    slug text PRIMARY KEY,
    kind text NOT NULL,
    title text NOT NULL,
    publisher text NOT NULL,
    license text NOT NULL,
    attribution text NOT NULL,
    url text,
    as_of date NOT NULL,
    places bigint NOT NULL
);

CREATE TABLE pub.place (
    id uuid PRIMARY KEY,
    kind text NOT NULL,
    name_ja text NOT NULL,
    name_kana text,
    name_en text,
    area_code char(5) REFERENCES pub.area DEFERRABLE INITIALLY DEFERRED,
    address text,
    whereabouts text,
    lon double precision,
    lat double precision,
    sort_key text NOT NULL,
    CHECK ((lon IS NULL) = (lat IS NULL))
);
CREATE INDEX place_in_list_order ON pub.place (sort_key COLLATE "C", id);

CREATE TABLE pub.condition (
    place_id uuid NOT NULL REFERENCES pub.place ON DELETE CASCADE,
    attribute text NOT NULL,
    value jsonb NOT NULL,
    agreement text NOT NULL,
    last_confirmed_on date NOT NULL,
    fresh_until date NOT NULL,
    supporting_sources bigint NOT NULL,
    methods text[] NOT NULL,
    differences jsonb NOT NULL,
    PRIMARY KEY (place_id, attribute)
);

-- The sources to credit for a place, in order: first the source of its
-- description.
CREATE TABLE pub.place_source (
    place_id uuid NOT NULL REFERENCES pub.place ON DELETE CASCADE,
    source_slug text NOT NULL REFERENCES pub.source DEFERRABLE INITIALLY DEFERRED,
    position integer NOT NULL,
    PRIMARY KEY (place_id, source_slug)
);
CREATE INDEX place_of_source ON pub.place_source (source_slug, position);

-- The rights of the three roles. The owner owns all of it.

REVOKE ALL ON SCHEMA meta, core, pub FROM PUBLIC;
REVOKE ALL ON ALL TABLES IN SCHEMA meta, core, pub FROM PUBLIC;

GRANT USAGE ON SCHEMA meta TO satorom_keeper, satorom_web;
GRANT SELECT ON meta.migration TO satorom_keeper, satorom_web;

-- The keeper reads and inserts. It updates and deletes nothing: the right
-- to update the table of the writers is what PostgreSQL asks of whoever
-- locks it, and that table holds no row.
GRANT USAGE ON SCHEMA core TO satorom_keeper;
GRANT SELECT, INSERT ON ALL TABLES IN SCHEMA core TO satorom_keeper;
GRANT UPDATE ON core.writing TO satorom_keeper;

GRANT USAGE ON SCHEMA pub TO satorom_keeper, satorom_web;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA pub TO satorom_keeper;
GRANT SELECT ON ALL TABLES IN SCHEMA pub TO satorom_web;
