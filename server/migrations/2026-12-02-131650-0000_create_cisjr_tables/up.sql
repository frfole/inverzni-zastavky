CREATE TABLE cisjr_bus_lines(
    line_number INT4 NOT NULL,
    CONSTRAINT cisjr_bus_lines__pk PRIMARY KEY (line_number)
);

COMMENT ON TABLE cisjr_bus_lines IS 'List of lines in CISJR';
COMMENT ON COLUMN cisjr_bus_lines.line_number IS '6-digit line number as defined by decree 122/2014 Sb.';

CREATE TABLE cisjr_bus_sequences(
    id SERIAL4 NOT NULL,
    line_number INT4 NOT NULL,
    hash INT8 NOT NULL,
    CONSTRAINT cisjr_bus_sequences__pk PRIMARY KEY (id),
    CONSTRAINT cisjr_bus_sequences__fk_line_number
        FOREIGN KEY (line_number)
            REFERENCES cisjr_bus_lines (line_number)
            ON DELETE RESTRICT ,
    CONSTRAINT cisjr_bus_sequences__uk_line_number_hash UNIQUE (line_number, hash)
);

COMMENT ON TABLE cisjr_bus_sequences IS 'Represents a sequence of stops of a line';
COMMENT ON COLUMN cisjr_bus_sequences.line_number IS 'Line number, this sequence is member of';
COMMENT ON COLUMN cisjr_bus_sequences.hash IS 'Hash (XXH3_64bits variant of xxHash) of stop names in the sequence ("stop_name_1@stop_name_1@...@stop_name_2")';

CREATE TABLE cisjr_bus_line_stops(
    id SERIAL8 NOT NULL,
    line_number INT4 NOT NULL,
    name VARCHAR(128) NOT NULL,
    CONSTRAINT cisjr_bus_line_stops__pk PRIMARY KEY (id),
    CONSTRAINT cisjr_bus_line_stops__fk_line_number
        FOREIGN KEY (line_number)
            REFERENCES cisjr_bus_lines (line_number)
            ON DELETE RESTRICT,
    CONSTRAINT cisjr_bus_line_stops__uk_line_number_name UNIQUE (line_number, name)
);

COMMENT ON TABLE cisjr_bus_line_stops IS 'Represents stops of a certain line';
COMMENT ON COLUMN cisjr_bus_line_stops.line_number IS 'Line number of the line, the stop is member of';
COMMENT ON COLUMN cisjr_bus_line_stops.name IS 'Name of the stop';

CREATE TABLE cisjr_bus_sequence_stops(
    sequence INT4 NOT NULL,
    position INT2 NOT NULL,
    stop INT8 NOT NULL,
    t_from_previous INTERVAL NULL,
    CONSTRAINT cisjr_bus_sequence_stops__pk PRIMARY KEY (sequence, position),
    CONSTRAINT cisjr_bus_sequence_stops__fk_sequence
        FOREIGN KEY (sequence)
            REFERENCES cisjr_bus_sequences (id)
            ON DELETE RESTRICT,
    CONSTRAINT cisjr_bus_sequence_stops__fk_stop
        FOREIGN KEY (stop)
            REFERENCES cisjr_bus_line_stops (id)
            ON DELETE RESTRICT
);

COMMENT ON TABLE cisjr_bus_sequence_stops IS 'Represents a list of stops that are part of line sequence';
COMMENT ON COLUMN cisjr_bus_sequence_stops.sequence IS 'Line sequence';
COMMENT ON COLUMN cisjr_bus_sequence_stops.position IS 'Position of the stop in the sequence';
COMMENT ON COLUMN cisjr_bus_sequence_stops.stop IS 'ID of the line stop';
COMMENT ON COLUMN cisjr_bus_sequence_stops.t_from_previous IS 'Time it takes the bus to travel from the previous stop';
