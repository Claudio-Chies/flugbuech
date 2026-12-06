use std::fmt::{self, Display};

use chrono::{DateTime, NaiveDate, Utc};
use diesel::sql_types::{BigInt, Bool, Date, Double, Integer, Nullable, Text};
use diesel::{Associations, Identifiable, Queryable, QueryableByName};
use postgis_diesel::{sql_types::Geography, types::Point};
use serde::Serialize;

use crate::schema::{
    flights, glider_check_reports, glider_checks, gliders, igcs, locations, reserve_repack_reports,
    reserve_repacks, reserves, users,
};

#[derive(Identifiable, Queryable, Serialize, PartialEq, Debug, Clone)]
#[diesel(table_name = users)]
pub struct User {
    pub id: i32,
    pub username: String,
    /// Password is automatically hashed on insert or update
    /// by a PostgreSQL trigger.
    pub password: String,
    /// Last used glider
    pub last_glider_id: Option<i32>,
    /// E-mail address
    pub email: String,
    /// When the user was created
    pub signed_up: DateTime<Utc>,
    /// Whether the user has opted in to receive news
    pub news_opt_in: bool,
}

#[derive(Identifiable, Queryable, Associations, AsChangeset, Serialize, PartialEq, Debug, Clone)]
#[diesel(treat_none_as_null = true)]
#[diesel(belongs_to(User, foreign_key = user_id))]
#[diesel(table_name = gliders)]
pub struct Glider {
    pub id: i32,
    pub user_id: i32,
    /// The model name, e.g. "Epsilon 8"
    pub model: String,
    /// The manufacturer name, e.g. "Advance"
    pub manufacturer: String,
    /// When was the glider acquired?
    pub since: Option<NaiveDate>,
    /// When was the glider sold / given away / thrown away?
    pub until: Option<NaiveDate>,
    /// Where did you get the glider from? (e.g. a shop, or a website)
    pub source: Option<String>,
    /// How much did the glider cost, in your currency?
    pub cost: Option<i32>,
    /// Add arbitrary comments about this glider
    pub comment: Option<String>,
    /// Interval between glider checks, in months. `None` disables check tracking.
    pub check_interval_months: Option<i32>,
}

impl Display for Glider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        write!(f, "{} {}", self.manufacturer, self.model)
    }
}

#[derive(Debug, QueryableByName, Serialize)]
#[diesel(table_name = gliders)]
pub struct GliderWithStats {
    // For field descriptions, see `Glider` model
    #[diesel(sql_type = Integer)]
    pub id: i32,
    #[diesel(sql_type = Integer)]
    pub user_id: i32,
    #[diesel(sql_type = Text)]
    pub model: String,
    #[diesel(sql_type = Text)]
    pub manufacturer: String,
    #[diesel(sql_type = Nullable<Date>)]
    pub since: Option<NaiveDate>,
    #[diesel(sql_type = Nullable<Date>)]
    pub until: Option<NaiveDate>,
    #[diesel(sql_type = Nullable<Text>)]
    pub source: Option<String>,
    #[diesel(sql_type = Nullable<Integer>)]
    pub cost: Option<i32>,
    #[diesel(sql_type = Nullable<Text>)]
    pub comment: Option<String>,
    #[diesel(sql_type = Nullable<Integer>)]
    pub check_interval_months: Option<i32>,
    /// Date of the most recent glider check
    #[diesel(sql_type = Nullable<Date>)]
    pub last_check: Option<NaiveDate>,
    #[diesel(sql_type = BigInt)]
    pub flights: i64,
    #[diesel(sql_type = BigInt)]
    pub seconds: i64,
    #[diesel(sql_type = Bool)]
    pub seconds_complete: bool,
}

#[derive(Insertable, Default)]
#[diesel(table_name = gliders)]
pub struct NewGlider {
    pub user_id: i32,
    pub model: String,
    pub manufacturer: String,
    pub since: Option<NaiveDate>,
    pub until: Option<NaiveDate>,
    pub source: Option<String>,
    pub cost: Option<i32>,
    pub comment: Option<String>,
    /// Interval between glider checks, in months. `None` disables check tracking.
    pub check_interval_months: Option<i32>,
}

#[derive(Identifiable, Queryable, Associations, AsChangeset, PartialEq, Debug, Clone)]
#[diesel(treat_none_as_null = true)]
#[diesel(belongs_to(Glider, foreign_key = glider_id))]
#[diesel(table_name = glider_checks)]
pub struct GliderCheck {
    pub id: i32,
    pub glider_id: i32,
    /// Date of the check
    pub date: NaiveDate,
    /// What was done
    pub description: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = glider_checks)]
pub struct NewGliderCheck {
    pub glider_id: i32,
    pub date: NaiveDate,
    pub description: String,
}

#[derive(Identifiable, Queryable, Insertable, Associations, Debug)]
#[diesel(primary_key(check_id))]
#[diesel(belongs_to(GliderCheck, foreign_key = check_id))]
#[diesel(table_name = glider_check_reports)]
pub struct GliderCheckReport {
    pub check_id: i32,
    /// PDF file contents
    pub data: Vec<u8>,
}

#[derive(Identifiable, Queryable, QueryableByName, Associations, AsChangeset, PartialEq, Debug, Clone)]
#[diesel(treat_none_as_null = true)]
#[diesel(belongs_to(User, foreign_key = user_id))]
#[diesel(table_name = reserves)]
pub struct Reserve {
    pub id: i32,
    pub user_id: i32,
    /// The manufacturer name, e.g. "Advance"
    pub manufacturer: String,
    /// The model name, e.g. "Companion SQR"
    pub model: String,
    /// Serial number
    pub serial_number: Option<String>,
    /// Harness the reserve is mounted in
    pub harness: Option<String>,
    /// When was the reserve acquired?
    pub since: Option<NaiveDate>,
    /// When was the reserve retired?
    pub until: Option<NaiveDate>,
    /// Arbitrary comments
    pub comment: Option<String>,
    /// Interval between repacks, in months. `None` disables repack tracking.
    pub repack_interval_months: Option<i32>,
}

#[derive(Debug, QueryableByName)]
pub struct ReserveWithLastRepack {
    #[diesel(embed)]
    pub reserve: Reserve,
    /// Date of the most recent repack
    #[diesel(sql_type = Nullable<Date>)]
    pub last_repack: Option<NaiveDate>,
}

#[derive(Insertable)]
#[diesel(table_name = reserves)]
#[diesel(treat_none_as_default_value = false)]
pub struct NewReserve {
    pub user_id: i32,
    pub manufacturer: String,
    pub model: String,
    pub serial_number: Option<String>,
    pub harness: Option<String>,
    pub since: Option<NaiveDate>,
    pub until: Option<NaiveDate>,
    pub comment: Option<String>,
    /// Interval between repacks, in months. `None` disables repack tracking.
    pub repack_interval_months: Option<i32>,
}

#[derive(Identifiable, Queryable, Associations, AsChangeset, PartialEq, Debug, Clone)]
#[diesel(treat_none_as_null = true)]
#[diesel(belongs_to(Reserve, foreign_key = reserve_id))]
#[diesel(table_name = reserve_repacks)]
pub struct ReserveRepack {
    pub id: i32,
    pub reserve_id: i32,
    /// Date of the repack
    pub date: NaiveDate,
    /// What was done / who packed it
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = reserve_repacks)]
pub struct NewReserveRepack {
    pub reserve_id: i32,
    pub date: NaiveDate,
    pub description: Option<String>,
}

#[derive(Identifiable, Queryable, Insertable, Associations, Debug)]
#[diesel(primary_key(repack_id))]
#[diesel(belongs_to(ReserveRepack, foreign_key = repack_id))]
#[diesel(table_name = reserve_repack_reports)]
pub struct ReserveRepackReport {
    pub repack_id: i32,
    /// PDF file contents
    pub data: Vec<u8>,
}

#[derive(Identifiable, Queryable, Associations, AsChangeset, Serialize, PartialEq, Debug, Clone)]
#[diesel(treat_none_as_null = true)]
#[diesel(belongs_to(User, foreign_key = user_id))]
#[diesel(table_name = locations)]
pub struct Location {
    pub id: i32,
    pub name: String,
    pub country: String,
    pub elevation: i32,
    pub user_id: i32,
    pub geog: Option<Point>,
}

#[derive(Insertable, Default)]
#[diesel(table_name = locations)]
pub struct NewLocation {
    pub name: String,
    pub country: String,
    pub elevation: i32,
    pub user_id: i32,
    pub geog: Option<Point>,
}

#[derive(QueryableByName, PartialEq, Debug, Clone)]
pub struct LocationWithDistance {
    #[diesel(sql_type = Integer)]
    pub id: i32,
    #[diesel(sql_type = Text)]
    pub name: String,
    #[diesel(sql_type = Text)]
    pub country: String,
    #[diesel(sql_type = Integer)]
    pub elevation: i32,
    #[diesel(sql_type = Integer)]
    pub user_id: i32,
    #[diesel(sql_type = Geography)]
    pub geog: Point,
    #[diesel(sql_type = Double)]
    pub distance: f64,
}

/// Locations with a count (e.g. landing count).
#[derive(QueryableByName, Serialize, PartialEq, Debug, Clone)]
pub struct LocationWithCount {
    #[diesel(sql_type = Integer)]
    pub id: i32,
    #[diesel(sql_type = Text)]
    pub name: String,
    #[diesel(sql_type = Text)]
    pub country: String,
    #[diesel(sql_type = Integer)]
    pub elevation: i32,
    #[diesel(sql_type = Integer)]
    pub user_id: i32,
    #[diesel(sql_type = Nullable<Geography>)]
    pub geog: Option<Point>,
    #[diesel(sql_type = BigInt)]
    pub count: i64,
}

#[derive(Identifiable, Queryable, Associations, AsChangeset, Serialize, PartialEq, Debug, Clone)]
#[diesel(treat_none_as_null = true)]
#[diesel(belongs_to(User, foreign_key = user_id))]
#[diesel(belongs_to(Glider, foreign_key = glider_id))]
#[diesel(table_name = flights)]
pub struct Flight {
    /// Primary key
    pub id: i32,
    /// The user-defined flight number
    pub number: Option<i32>,
    /// The pilot
    pub user_id: i32,
    /// The glider
    pub glider_id: Option<i32>,
    /// Launch location
    pub launch_at: Option<i32>,
    /// Landing location
    pub landing_at: Option<i32>,
    /// Time of launch
    pub launch_time: Option<DateTime<Utc>>,
    /// Time of landing
    pub landing_time: Option<DateTime<Utc>>,
    /// GPS track length
    pub track_distance: Option<f32>,
    /// XContest tracktype (free_flight, flat_triangle or fai_triangle)
    /// TODO: Proper newtype
    pub xcontest_tracktype: Option<String>,
    /// XContest distance
    pub xcontest_distance: Option<f32>,
    /// XContest URL
    pub xcontest_url: Option<String>,
    /// Comment your flight
    pub comment: Option<String>,
    /// Link to a video of your flight
    pub video_url: Option<String>,
    /// When the flight was entered into Flugbuech
    pub created_at: DateTime<Utc>,
    /// Whether you hiked up to launch
    pub hikeandfly: bool,
}

#[derive(Insertable, Default)]
#[diesel(table_name = flights)]
pub struct NewFlight {
    /// The user-defined flight number
    pub number: Option<i32>,
    /// The pilot
    pub user_id: i32,
    /// The glider
    pub glider_id: Option<i32>,
    /// Launch location
    pub launch_at: Option<i32>,
    /// Landing location
    pub landing_at: Option<i32>,
    /// Time of launch
    pub launch_time: Option<DateTime<Utc>>,
    /// Time of landing
    pub landing_time: Option<DateTime<Utc>>,
    /// GPS track length
    pub track_distance: Option<f32>,
    /// XContest tracktype (free_flight, flat_triangle or fai_triangle)
    pub xcontest_tracktype: Option<String>,
    /// XContest distance
    pub xcontest_distance: Option<f32>,
    /// XContest URL
    pub xcontest_url: Option<String>,
    /// Comment your flight
    pub comment: Option<String>,
    /// Link to a video of your flight
    pub video_url: Option<String>,
    /// Whether you hiked up to launch
    pub hikeandfly: bool,
}

#[derive(Identifiable, Queryable, Insertable, PartialEq, Debug, Clone)]
#[diesel(primary_key(flight_id))]
#[diesel(table_name = igcs)]
pub struct Igc {
    /// The flight
    pub flight_id: i32,
    /// IGC file contents
    pub data: Vec<u8>,
}
