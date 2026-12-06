//! Reserve parachute views.

use chrono::NaiveDate;
use rocket::{
    delete, error, get,
    http::{ContentType, Status},
    post, routes,
    serde::json::Json,
    Route,
};
use serde::{Deserialize, Serialize};

use crate::{
    auth, data,
    maintenance::{
        non_empty, parse_date_range, validate_interval, ApiMaintenanceEntry, MaintenanceEntryForm,
    },
    models::{NewReserve, NewReserveRepack, Reserve, ReserveRepack, ReserveWithLastRepack, User},
    responders::{ApiError, FileAttachment},
};

// Forms

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ReserveCreateUpdateForm {
    manufacturer: String,
    model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    serial_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    harness: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    since: Option<String>, // ISO date (e.g. 2010-11-30)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    until: Option<String>, // ISO date (e.g. 2010-11-30)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    comment: Option<String>,
    /// Interval between repacks, in months. If the field is missing, the
    /// default is used. If it is `null`, repack tracking is disabled.
    #[serde(
        default = "default_repack_interval_months",
        skip_serializing_if = "Option::is_none"
    )]
    repack_interval_months: Option<i32>,
}

/// Default interval between reserve repacks, in months.
pub const DEFAULT_REPACK_INTERVAL_MONTHS: i32 = 12;

fn default_repack_interval_months() -> Option<i32> {
    Some(DEFAULT_REPACK_INTERVAL_MONTHS)
}

/// Validated reserve form.
struct ValidatedReserve {
    manufacturer: String,
    model: String,
    serial_number: Option<String>,
    harness: Option<String>,
    since: Option<NaiveDate>,
    until: Option<NaiveDate>,
    comment: Option<String>,
    repack_interval_months: Option<i32>,
}

impl ReserveCreateUpdateForm {
    fn validate(self) -> Result<ValidatedReserve, ApiError> {
        let manufacturer = self.manufacturer.trim().to_string();
        let model = self.model.trim().to_string();
        if manufacturer.is_empty() || model.is_empty() {
            return Err(ApiError::InvalidData {
                message: "Manufacturer and model must not be empty".into(),
            });
        }
        let (since, until) = parse_date_range(self.since, self.until)?;
        Ok(ValidatedReserve {
            manufacturer,
            model,
            serial_number: non_empty(self.serial_number),
            harness: non_empty(self.harness),
            since,
            until,
            comment: non_empty(self.comment),
            repack_interval_months: validate_interval(self.repack_interval_months)?,
        })
    }
}

// API types

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ApiReserve {
    id: i32,
    manufacturer: String,
    model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    serial_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    harness: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    since: Option<String>, // ISO date (e.g. 2010-11-30)
    #[serde(skip_serializing_if = "Option::is_none")]
    until: Option<String>, // ISO date (e.g. 2010-11-30)
    #[serde(skip_serializing_if = "Option::is_none")]
    comment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    repack_interval_months: Option<i32>,
    /// ISO date of the most recent repack
    #[serde(skip_serializing_if = "Option::is_none")]
    last_repack: Option<String>,
}

impl From<ReserveWithLastRepack> for ApiReserve {
    fn from(value: ReserveWithLastRepack) -> Self {
        let ReserveWithLastRepack { reserve, last_repack } = value;
        ApiReserve {
            id: reserve.id,
            manufacturer: reserve.manufacturer,
            model: reserve.model,
            serial_number: reserve.serial_number,
            harness: reserve.harness,
            since: reserve.since.map(|date| date.to_string()),
            until: reserve.until.map(|date| date.to_string()),
            comment: reserve.comment,
            repack_interval_months: reserve.repack_interval_months,
            last_repack: last_repack.map(|date| date.to_string()),
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiReserves {
    /// List of user's reserves.
    reserves: Vec<ApiReserve>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiReserveDetails {
    reserve: ApiReserve,
    /// Repacks, newest first.
    repacks: Vec<ApiMaintenanceEntry>,
}

impl From<(ReserveRepack, bool)> for ApiMaintenanceEntry {
    fn from((repack, has_report): (ReserveRepack, bool)) -> Self {
        ApiMaintenanceEntry {
            id: repack.id,
            date: repack.date.to_string(),
            description: repack.description,
            has_report,
        }
    }
}

// Helpers

/// Load the reserve with the specified ID. Return `NotFound` if it doesn't
/// exist or doesn't belong to the user.
async fn load_owned_reserve(database: &data::Database, user: &User, id: i32) -> Result<Reserve, ApiError> {
    database
        .run(move |db| data::get_reserve_by_id(db, id))
        .await
        .filter(|reserve| reserve.user_id == user.id)
        .ok_or(ApiError::NotFound)
}

/// Load the repack with the specified ID. Return `NotFound` if it doesn't
/// exist or doesn't belong to the specified (owned) reserve.
async fn load_owned_repack(
    database: &data::Database,
    user: &User,
    reserve_id: i32,
    repack_id: i32,
) -> Result<ReserveRepack, ApiError> {
    let reserve = load_owned_reserve(database, user, reserve_id).await?;
    database
        .run(move |db| data::get_reserve_repack_by_id(db, repack_id))
        .await
        .filter(|repack| repack.reserve_id == reserve.id)
        .ok_or(ApiError::NotFound)
}

fn internal_error(e: impl std::fmt::Debug) -> ApiError {
    error!("Database error: {:?}", e);
    ApiError::IoError {
        message: "Internal server error".into(),
    }
}

// API endpoints: Reserves

#[get("/reserves")]
pub async fn list(database: data::Database, user: auth::AuthUser) -> Json<ApiReserves> {
    let user = user.into_inner();
    let reserves = database
        .run(move |db| data::get_reserves_with_last_repack_for_user(db, &user))
        .await
        .into_iter()
        .map(Into::into)
        .collect();
    Json(ApiReserves { reserves })
}

#[get("/reserves", rank = 2)]
pub fn list_nologin() -> ApiError {
    ApiError::MissingAuthentication
}

#[get("/reserves/<id>")]
pub async fn get(
    user: auth::AuthUser,
    database: data::Database,
    id: i32,
) -> Result<Json<ApiReserveDetails>, ApiError> {
    let user = user.into_inner();
    let reserve = load_owned_reserve(&database, &user, id).await?;
    let repacks = database.run(move |db| data::get_reserve_repacks(db, id)).await;
    let last_repack = repacks.first().map(|(repack, _)| repack.date);
    Ok(Json(ApiReserveDetails {
        reserve: ReserveWithLastRepack { reserve, last_repack }.into(),
        repacks: repacks.into_iter().map(Into::into).collect(),
    }))
}

#[get("/reserves/<id>", rank = 2)]
#[allow(unused_variables)]
pub fn get_nologin(id: i32) -> ApiError {
    ApiError::MissingAuthentication
}

#[post("/reserves", data = "<data>")]
pub async fn add(
    user: auth::AuthUser,
    database: data::Database,
    data: Json<ReserveCreateUpdateForm>,
) -> Result<Status, ApiError> {
    let user = user.into_inner();
    let form = data.into_inner().validate()?;
    let reserve = NewReserve {
        user_id: user.id,
        manufacturer: form.manufacturer,
        model: form.model,
        serial_number: form.serial_number,
        harness: form.harness,
        since: form.since,
        until: form.until,
        comment: form.comment,
        repack_interval_months: form.repack_interval_months,
    };
    database
        .run(move |db| data::create_reserve(db, reserve))
        .await
        .map_err(internal_error)?;
    log::info!("Created reserve for user {}", user.id);
    Ok(Status::Created)
}

#[post("/reserves", rank = 2)]
pub fn add_nologin() -> ApiError {
    ApiError::MissingAuthentication
}

#[post("/reserves/<id>", data = "<data>")]
pub async fn edit(
    user: auth::AuthUser,
    database: data::Database,
    id: i32,
    data: Json<ReserveCreateUpdateForm>,
) -> Result<Status, ApiError> {
    let user = user.into_inner();
    let mut reserve = load_owned_reserve(&database, &user, id).await?;
    let form = data.into_inner().validate()?;
    reserve.manufacturer = form.manufacturer;
    reserve.model = form.model;
    reserve.serial_number = form.serial_number;
    reserve.harness = form.harness;
    reserve.since = form.since;
    reserve.until = form.until;
    reserve.comment = form.comment;
    reserve.repack_interval_months = form.repack_interval_months;
    database
        .run(move |db| data::update_reserve(db, &reserve))
        .await
        .map_err(internal_error)?;
    Ok(Status::NoContent)
}

#[post("/reserves/<id>", rank = 2)]
#[allow(unused_variables)]
pub fn edit_nologin(id: i32) -> ApiError {
    ApiError::MissingAuthentication
}

#[delete("/reserves/<id>")]
pub async fn delete(user: auth::AuthUser, database: data::Database, id: i32) -> Result<Status, ApiError> {
    let user = user.into_inner();
    let reserve = load_owned_reserve(&database, &user, id).await?;
    database
        .run(move |db| data::delete_reserve(db, &reserve))
        .await
        .map_err(internal_error)?;
    log::info!("Deleted reserve with ID {}", id);
    Ok(Status::NoContent)
}

#[delete("/reserves/<id>", rank = 2)]
#[allow(unused_variables)]
pub fn delete_nologin(id: i32) -> ApiError {
    ApiError::MissingAuthentication
}

// API endpoints: Repacks

#[post("/reserves/<id>/repacks", data = "<data>")]
pub async fn add_repack(
    user: auth::AuthUser,
    database: data::Database,
    id: i32,
    data: Json<MaintenanceEntryForm>,
) -> Result<Status, ApiError> {
    let user = user.into_inner();
    let reserve = load_owned_reserve(&database, &user, id).await?;
    let entry = data.into_inner().validate(false)?;
    let new_repack = NewReserveRepack {
        reserve_id: reserve.id,
        date: entry.date,
        description: entry.description,
    };
    let report = match entry.report {
        data::ReportUpdate::Replace(bytes) => Some(bytes),
        _ => None,
    };
    database
        .run(move |db| data::create_reserve_repack(db, new_repack, report))
        .await
        .map_err(internal_error)?;
    log::info!("Created repack for reserve {}", id);
    Ok(Status::Created)
}

#[post("/reserves/<id>/repacks", rank = 2)]
#[allow(unused_variables)]
pub fn add_repack_nologin(id: i32) -> ApiError {
    ApiError::MissingAuthentication
}

#[post("/reserves/<id>/repacks/<repack_id>", data = "<data>")]
pub async fn edit_repack(
    user: auth::AuthUser,
    database: data::Database,
    id: i32,
    repack_id: i32,
    data: Json<MaintenanceEntryForm>,
) -> Result<Status, ApiError> {
    let user = user.into_inner();
    let mut repack = load_owned_repack(&database, &user, id, repack_id).await?;
    let entry = data.into_inner().validate(false)?;
    repack.date = entry.date;
    repack.description = entry.description;
    let report = entry.report;
    database
        .run(move |db| data::update_reserve_repack(db, &repack, report))
        .await
        .map_err(internal_error)?;
    Ok(Status::NoContent)
}

#[post("/reserves/<id>/repacks/<repack_id>", rank = 2)]
#[allow(unused_variables)]
pub fn edit_repack_nologin(id: i32, repack_id: i32) -> ApiError {
    ApiError::MissingAuthentication
}

#[delete("/reserves/<id>/repacks/<repack_id>")]
pub async fn delete_repack(
    user: auth::AuthUser,
    database: data::Database,
    id: i32,
    repack_id: i32,
) -> Result<Status, ApiError> {
    let user = user.into_inner();
    let repack = load_owned_repack(&database, &user, id, repack_id).await?;
    database
        .run(move |db| data::delete_reserve_repack(db, &repack))
        .await
        .map_err(internal_error)?;
    log::info!("Deleted reserve repack with ID {}", repack_id);
    Ok(Status::NoContent)
}

#[delete("/reserves/<id>/repacks/<repack_id>", rank = 2)]
#[allow(unused_variables)]
pub fn delete_repack_nologin(id: i32, repack_id: i32) -> ApiError {
    ApiError::MissingAuthentication
}

#[get("/reserves/<id>/repacks/<repack_id>/report")]
pub async fn repack_report(
    user: auth::AuthUser,
    database: data::Database,
    id: i32,
    repack_id: i32,
) -> Result<FileAttachment, ApiError> {
    let user = user.into_inner();
    let repack = load_owned_repack(&database, &user, id, repack_id).await?;
    let data = database
        .run(move |db| data::get_reserve_repack_report(db, repack.id))
        .await
        .ok_or(ApiError::NotFound)?;
    Ok(FileAttachment::new(
        data,
        ContentType::PDF,
        format!("reserve-repack-{}.pdf", repack_id),
    ))
}

#[get("/reserves/<id>/repacks/<repack_id>/report", rank = 2)]
#[allow(unused_variables)]
pub fn repack_report_nologin(id: i32, repack_id: i32) -> ApiError {
    ApiError::MissingAuthentication
}

/// Return vec of all API routes.
pub fn api_routes() -> Vec<Route> {
    routes![
        list,
        list_nologin,
        get,
        get_nologin,
        add,
        add_nologin,
        edit,
        edit_nologin,
        delete,
        delete_nologin,
        add_repack,
        add_repack_nologin,
        edit_repack,
        edit_repack_nologin,
        delete_repack,
        delete_repack_nologin,
        repack_report,
        repack_report_nologin,
    ]
}

#[cfg(test)]
mod tests {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    use rocket::{self, http::ContentType, local::blocking::Client};

    use crate::test_utils::{make_test_config, DbTestContext};

    use super::*;

    /// Create a new test client. Cookie tracking is disabled.
    fn make_client() -> Client {
        let app = rocket::custom(make_test_config())
            .attach(data::Database::fairing())
            .mount("/", api_routes());
        Client::untracked(app).expect("valid rocket instance")
    }

    #[test]
    fn reserves_and_repacks() {
        let ctx = DbTestContext::new();
        let client = make_client();

        macro_rules! post {
            ($url:expr, $body:expr, $cookie:expr) => {
                client
                    .post($url)
                    .header(ContentType::JSON)
                    .body($body)
                    .private_cookie($cookie)
                    .cookie(ctx.username_cookie())
                    .dispatch()
            };
        }
        macro_rules! list {
            ($cookie:expr) => {
                client
                    .get("/reserves")
                    .private_cookie($cookie)
                    .cookie(ctx.username_cookie())
                    .dispatch()
                    .into_json::<ApiReserves>()
                    .unwrap()
                    .reserves
            };
        }

        // Add two identical reserves (duplicates allowed)
        let body = r#"{"manufacturer": "Advance", "model": "Companion SQR", "serialNumber": "A1", "harness": "Lightness 3", "since": "2023-04-01"}"#;
        assert_eq!(
            post!("/reserves", body, ctx.auth_cookie_user1()).status(),
            Status::Created
        );
        assert_eq!(
            post!(
                "/reserves",
                r#"{"manufacturer": "Advance", "model": "Companion SQR", "repackIntervalMonths": 12}"#,
                ctx.auth_cookie_user1()
            )
            .status(),
            Status::Created
        );

        // Invalid data
        for body in [
            r#"{"manufacturer": "", "model": "X"}"#,
            r#"{"manufacturer": "A", "model": "X", "repackIntervalMonths": -1}"#,
            r#"{"manufacturer": "A", "model": "X", "since": "yesterday"}"#,
        ] {
            assert_eq!(
                post!("/reserves", body, ctx.auth_cookie_user1()).status(),
                Status::BadRequest
            );
        }

        let reserves = list!(ctx.auth_cookie_user1());
        assert_eq!(reserves.len(), 2);
        assert!(list!(ctx.auth_cookie_user2()).is_empty());
        let reserve = reserves.iter().find(|r| r.serial_number.is_some()).unwrap();
        assert_eq!(reserve.serial_number.as_deref(), Some("A1"));
        assert_eq!(reserve.harness.as_deref(), Some("Lightness 3"));
        assert_eq!(reserve.since.as_deref(), Some("2023-04-01"));
        // Default interval when field is missing
        assert_eq!(reserve.repack_interval_months, Some(12));
        assert!(reserve.last_repack.is_none());
        let id = reserve.id;

        // Edit reserve, disable interval with null
        let resp = post!(
            format!("/reserves/{}", id),
            r#"{"manufacturer": "Advance", "model": "Companion SQR", "harness": "Impress 4", "repackIntervalMonths": null}"#,
            ctx.auth_cookie_user1()
        );
        assert_eq!(resp.status(), Status::NoContent);
        let resp = post!(
            format!("/reserves/{}", id),
            r#"{"manufacturer": "Hacked", "model": "X"}"#,
            ctx.auth_cookie_user2()
        );
        assert_eq!(resp.status(), Status::NotFound);

        // Add repacks
        let pdf = b"%PDF-1.4 repack".to_vec();
        let url = format!("/reserves/{}/repacks", id);
        let resp = post!(
            &url,
            format!(
                r#"{{"date": "2024-06-01", "reportData": "{}"}}"#,
                URL_SAFE_NO_PAD.encode(&pdf)
            ),
            ctx.auth_cookie_user1()
        );
        assert_eq!(resp.status(), Status::Created);
        let resp = post!(
            &url,
            r#"{"date": "2023-12-01", "description": "Packed by Flycenter"}"#,
            ctx.auth_cookie_user1()
        );
        assert_eq!(resp.status(), Status::Created);
        assert_eq!(
            post!(&url, r#"{"date": "2024-06-01"}"#, ctx.auth_cookie_user2()).status(),
            Status::NotFound
        );

        // Details
        let details = client
            .get(format!("/reserves/{}", id))
            .private_cookie(ctx.auth_cookie_user1())
            .cookie(ctx.username_cookie())
            .dispatch()
            .into_json::<ApiReserveDetails>()
            .unwrap();
        assert_eq!(details.reserve.harness.as_deref(), Some("Impress 4"));
        assert_eq!(details.reserve.repack_interval_months, None);
        assert_eq!(details.reserve.serial_number, None);
        assert_eq!(details.reserve.last_repack.as_deref(), Some("2024-06-01"));
        assert_eq!(details.repacks.len(), 2);
        assert!(details.repacks[0].has_report);
        assert_eq!(
            details.repacks[1].description.as_deref(),
            Some("Packed by Flycenter")
        );
        let repack_id = details.repacks[0].id;
        assert_eq!(
            list!(ctx.auth_cookie_user1())
                .into_iter()
                .find(|r| r.id == id)
                .unwrap()
                .last_repack
                .as_deref(),
            Some("2024-06-01")
        );

        // Download report
        let report_url = format!("/reserves/{}/repacks/{}/report", id, repack_id);
        let resp = client
            .get(&report_url)
            .private_cookie(ctx.auth_cookie_user1())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.status(), Status::Ok);
        assert_eq!(resp.into_bytes().unwrap(), pdf);
        let resp = client
            .get(&report_url)
            .private_cookie(ctx.auth_cookie_user2())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.status(), Status::NotFound);

        // Replace report
        let pdf2 = b"%PDF-1.4 new".to_vec();
        let resp = post!(
            format!("/reserves/{}/repacks/{}", id, repack_id),
            format!(
                r#"{{"date": "2024-06-01", "reportData": "{}"}}"#,
                URL_SAFE_NO_PAD.encode(&pdf2)
            ),
            ctx.auth_cookie_user1()
        );
        assert_eq!(resp.status(), Status::NoContent);
        let resp = client
            .get(&report_url)
            .private_cookie(ctx.auth_cookie_user1())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.into_bytes().unwrap(), pdf2);

        // Delete repack, then reserve (cascade)
        let resp = client
            .delete(format!("/reserves/{}/repacks/{}", id, repack_id))
            .private_cookie(ctx.auth_cookie_user1())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.status(), Status::NoContent);
        let resp = client
            .delete(format!("/reserves/{}", id))
            .private_cookie(ctx.auth_cookie_user2())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.status(), Status::NotFound);
        let resp = client
            .delete(format!("/reserves/{}", id))
            .private_cookie(ctx.auth_cookie_user1())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.status(), Status::NoContent);
        assert_eq!(list!(ctx.auth_cookie_user1()).len(), 1);
        assert!(data::get_reserve_repacks(&mut ctx.force_get_conn(), id).is_empty());
    }
}
