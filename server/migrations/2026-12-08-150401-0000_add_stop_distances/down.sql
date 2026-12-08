DROP TABLE cisjr_bus_stop_distances;

ALTER TABLE cisjr_bus_sequence_stops ADD COLUMN t_from_previous INTERVAL NULL;
COMMENT ON COLUMN cisjr_bus_sequence_stops.t_from_previous IS 'Time it takes the bus to travel from the previous stop';
