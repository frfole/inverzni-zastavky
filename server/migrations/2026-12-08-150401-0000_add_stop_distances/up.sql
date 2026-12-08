ALTER TABLE cisjr_bus_sequence_stops DROP COLUMN t_from_previous;

CREATE TABLE cisjr_bus_stop_distances(
    id SERIAL4 NOT NULL,
    from_stop INT8 NOT NULL,
    to_stop INT8 NOT NULL,
    distance INT4 NOT NULL,
    CONSTRAINT cisjr_bus_stop_distances__pk PRIMARY KEY (id),
    CONSTRAINT cisjr_bus_stop_distances__uk UNIQUE (from_stop, to_stop),
    CONSTRAINT cisjr_bus_stop_distances__ck_stop_order CHECK ( from_stop < to_stop ),
    CONSTRAINT cisjr_bus_stop_distances__fk_from
        FOREIGN KEY (from_stop)
            REFERENCES cisjr_bus_line_stops (id)
            ON DELETE CASCADE,
    CONSTRAINT cisjr_bus_stop_distances__fk_to
        FOREIGN KEY (to_stop)
            REFERENCES cisjr_bus_line_stops (id)
            ON DELETE CASCADE
);

COMMENT ON TABLE cisjr_bus_stop_distances IS 'Holds distances between stops';
COMMENT ON COLUMN cisjr_bus_stop_distances.from_stop IS 'First (having lower ID) bus stop';
COMMENT ON COLUMN cisjr_bus_stop_distances.to_stop IS 'Second (having higher ID) bus stop';
COMMENT ON COLUMN cisjr_bus_stop_distances.distance IS 'Distance between the stops in meters. This is only rough and rounded distance.';
