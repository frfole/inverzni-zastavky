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
