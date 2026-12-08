use chrono::NaiveDateTime;
use diesel::{HasQuery, Insertable};

#[derive(HasQuery)]
#[diesel(table_name = crate::schema::sources)]
pub struct Source {
    pub id: i32,
    pub identifier: String,
    pub name: String,
    pub imported_at: NaiveDateTime,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::sources)]
pub struct NewSource<'a> {
    pub identifier: &'a str,
    pub name: &'a str,
    pub imported_at: NaiveDateTime,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::source_links)]
pub struct NewSourceLink<'a> {
    pub source: i32,
    pub link: &'a str,
    pub note: &'a str,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::external_stops)]
pub struct NewExternalStop<'a> {
    pub source: i32,
    pub is_group_member: bool,
    pub in_source_id: Option<i32>,
    pub name: Option<&'a str>,
    pub wgs84_x: f64,
    pub wgs84_y: f64,
}
