// @generated automatically by Diesel CLI.

diesel::table! {
    cisjr_bus_line_stops (id) {
        id -> Int8,
        line_number -> Int4,
        #[max_length = 128]
        name -> Varchar,
    }
}

diesel::table! {
    cisjr_bus_lines (line_number) {
        line_number -> Int4,
    }
}

diesel::table! {
    cisjr_bus_sequence_stops (sequence, position) {
        sequence -> Int4,
        position -> Int2,
        stop -> Int8,
        t_from_previous -> Nullable<Interval>,
    }
}

diesel::table! {
    cisjr_bus_sequences (id) {
        id -> Int4,
        line_number -> Int4,
        hash -> Int8,
    }
}

diesel::joinable!(cisjr_bus_line_stops -> cisjr_bus_lines (line_number));
diesel::joinable!(cisjr_bus_sequence_stops -> cisjr_bus_line_stops (stop));
diesel::joinable!(cisjr_bus_sequence_stops -> cisjr_bus_sequences (sequence));
diesel::joinable!(cisjr_bus_sequences -> cisjr_bus_lines (line_number));

diesel::allow_tables_to_appear_in_same_query!(
    cisjr_bus_line_stops,
    cisjr_bus_lines,
    cisjr_bus_sequence_stops,
    cisjr_bus_sequences,
);
