CREATE TABLE external_stops(
    id SERIAL8 NOT NULL,
    source INT4 NOT NULL,
    in_source_id INT4 NULL,
    name VARCHAR(256) NULL,
    wgs84_x FLOAT8 NOT NULL,
    wgs84_y FLOAT8 NOT NULL,
    is_group_member BOOLEAN NOT NULL,
    CONSTRAINT external_stops__pk PRIMARY KEY (id),
    CONSTRAINT external_stops__fk_source
        FOREIGN KEY (source)
            REFERENCES sources (id)
            ON DELETE RESTRICT,
    CONSTRAINT external_stops__uk_source UNIQUE (source, in_source_id)
);

COMMENT ON TABLE external_stops IS 'Stops imported from external sources';
COMMENT ON COLUMN external_stops.source IS 'Reference to source from which the data come';
COMMENT ON COLUMN external_stops.in_source_id IS 'ID of the stop in the external source';
COMMENT ON COLUMN external_stops.name IS 'Name of the stop in the external source';
COMMENT ON COLUMN external_stops.wgs84_x IS 'First coordinate (lat) of the stop in EPSG:4326';
COMMENT ON COLUMN external_stops.wgs84_y IS 'Second coordinate (lon) of the stop in EPSG:4326';
COMMENT ON COLUMN external_stops.is_group_member IS 'Whatever the point is member of group (stops with the same name close to each other)';
