use diesel::{HasQuery, Insertable};
use serde::Serialize;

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

#[derive(HasQuery, Serialize)]
#[diesel(table_name = crate::schema::external_stops)]
pub struct ExternalStop {
    pub id: i64,
    pub source: i32,
    pub is_group_member: bool,
    pub in_source_id: Option<i32>,
    pub name: Option<String>,
    pub wgs84_x: f64,
    pub wgs84_y: f64,
}
