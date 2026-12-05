use diesel::{HasQuery, Insertable};

#[derive(HasQuery, Insertable)]
#[diesel(table_name = crate::schema::cisjr_bus_lines)]
pub struct BusLine {
    pub line_number: i32,
}

#[derive(HasQuery, Debug)]
#[diesel(table_name = crate::schema::cisjr_bus_line_stops)]
pub struct LineStop {
    pub id: i64,
    pub line_number: i32,
    pub name: String,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::cisjr_bus_line_stops)]
pub struct NewLineStop<'a> {
    pub line_number: i32,
    pub name: &'a str,
}

#[derive(HasQuery)]
#[diesel(table_name = crate::schema::cisjr_bus_sequences)]
pub struct BusSequence {
    pub id: i32,
    pub line_number: i32,
    pub hash: i64,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::cisjr_bus_sequences)]
pub struct NewBusSequence {
    pub line_number: i32,
    pub hash: i64,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::cisjr_bus_sequence_stops)]
pub struct NewBusSequenceStop {
    pub sequence: i32,
    pub position: i16,
    pub stop: i64,
}
