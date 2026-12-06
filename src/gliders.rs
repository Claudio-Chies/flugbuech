//! Glider views.

use diesel::result::{DatabaseErrorKind, Error as DieselError};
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
    maintenance::{parse_date_range, validate_interval, ApiMaintenanceEntry, MaintenanceEntryForm},
    models::{Glider, GliderCheck, GliderWithStats, NewGlider, NewGliderCheck, User},
    responders::{ApiError, FileAttachment, RocketError},
};

// Forms

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GliderCreateUpdateForm {
    manufacturer: String,
    model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    since: Option<String>, // ISO date (e.g. 2010-11-30) // TODO: Use OptionResult<NaiveDate>
    #[serde(skip_serializing_if = "Option::is_none")]
    until: Option<String>, // ISO date (e.g. 2010-11-30) // TODO: Use OptionResult<NaiveDate>
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cost: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    comment: Option<String>,
    /// Interval between glider checks, in months. If not set, check tracking
    /// is disabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    check_interval_months: Option<i32>,
}

// API types

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ApiGlider {
    id: i32,
    manufacturer: String,
    model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    since: Option<String>, // ISO date (e.g. 2010-11-30) // TODO: Use OptionResult<NaiveDate>
    #[serde(skip_serializing_if = "Option::is_none")]
    until: Option<String>, // ISO date (e.g. 2010-11-30) // TODO: Use OptionResult<NaiveDate>
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cost: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    comment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    check_interval_months: Option<i32>,
    /// ISO date of the most recent check
    #[serde(skip_serializing_if = "Option::is_none")]
    last_check: Option<String>,
    stats: ApiGliderStats,
}

impl From<GliderWithStats> for ApiGlider {
    fn from(glider: GliderWithStats) -> Self {
        ApiGlider {
            id: glider.id,
            manufacturer: glider.manufacturer,
            model: glider.model,
            since: glider.since.map(|date| date.to_string()),
            until: glider.until.map(|date| date.to_string()),
            source: glider.source,
            cost: glider.cost,
            comment: glider.comment,
            check_interval_months: glider.check_interval_months,
            last_check: glider.last_check.map(|date| date.to_string()),
            stats: ApiGliderStats {
                flights: glider.flights,
                seconds: glider.seconds,
                seconds_complete: glider.seconds_complete,
            },
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ApiGliderStats {
    flights: i64,
    seconds: i64,
    seconds_complete: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiGliders {
    /// List of user's gliders.
    gliders: Vec<ApiGlider>,
    /// The user's last used glider ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    last_glider_id: Option<i32>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiGliderDetails {
    glider: ApiGlider,
    /// Glider checks, newest first.
    checks: Vec<ApiMaintenanceEntry>,
}

impl From<(GliderCheck, bool)> for ApiMaintenanceEntry {
    fn from((check, has_report): (GliderCheck, bool)) -> Self {
        ApiMaintenanceEntry {
            id: check.id,
            date: check.date.to_string(),
            description: Some(check.description),
            has_report,
        }
    }
}

// Helpers

/// Load the glider with the specified ID. Return `NotFound` if it doesn't
/// exist or doesn't belong to the user.
async fn load_owned_glider(database: &data::Database, user: &User, id: i32) -> Result<Glider, ApiError> {
    database
        .run(move |db| data::get_glider_by_id(db, id))
        .await
        .filter(|glider| glider.user_id == user.id)
        .ok_or(ApiError::NotFound)
}

/// Load the glider check with the specified ID. Return `NotFound` if it
/// doesn't exist or doesn't belong to the specified (owned) glider.
async fn load_owned_check(
    database: &data::Database,
    user: &User,
    glider_id: i32,
    check_id: i32,
) -> Result<GliderCheck, ApiError> {
    let glider = load_owned_glider(database, user, glider_id).await?;
    database
        .run(move |db| data::get_glider_check_by_id(db, check_id))
        .await
        .filter(|check| check.glider_id == glider.id)
        .ok_or(ApiError::NotFound)
}

fn internal_error(e: impl std::fmt::Debug) -> ApiError {
    error!("Database error: {:?}", e);
    ApiError::IoError {
        message: "Internal server error".into(),
    }
}

// API endpoints

#[get("/gliders")]
pub async fn list(database: data::Database, user: auth::AuthUser) -> Json<ApiGliders> {
    let user = user.into_inner();

    // Get all gliders for user
    let gliders: Vec<ApiGlider> = database
        .run({
            let user = user.clone();
            move |db| data::get_gliders_with_stats_for_user(db, &user)
        })
        .await
        .into_iter()
        .map(Into::into)
        .collect();

    Json(ApiGliders {
        gliders,
        last_glider_id: user.last_glider_id,
    })
}

#[get("/gliders", rank = 2)]
pub fn list_nologin() -> ApiError {
    ApiError::MissingAuthentication
}

#[post("/gliders", data = "<data>")]
pub async fn add(
    user: auth::AuthUser,
    database: data::Database,
    data: Json<GliderCreateUpdateForm>,
) -> Result<Status, (Status, Json<RocketError>)> {
    log::debug!("gliders::add");
    let user = user.into_inner();

    // Destructure data
    let GliderCreateUpdateForm {
        manufacturer,
        model,
        since,
        until,
        source,
        cost,
        comment,
        check_interval_months,
    } = data.into_inner();

    // Validate
    let invalid = |e: ApiError| {
        let message = match e {
            ApiError::InvalidData { message } => message,
            _ => "Invalid data".into(),
        };
        RocketError::new(Status::BadRequest, "InvalidData", message)
    };
    let check_interval_months = validate_interval(check_interval_months).map_err(invalid)?;
    let (since, until) = parse_date_range(since, until).map_err(invalid)?;

    // Create model
    let glider = NewGlider {
        user_id: user.id,
        manufacturer,
        model,
        since,
        until,
        source,
        cost,
        comment,
        check_interval_months,
    };

    // Create database entry
    match database.run(move |db| data::create_glider(db, glider)).await {
        Ok(_) => {
            // Glider created
            log::info!("Created glider for user {}", user.id);
            Ok(Status::Created)
        }
        Err(DieselError::DatabaseError(DatabaseErrorKind::UniqueViolation, _info)) => Err(RocketError::new(
            Status::Conflict,
            "Conflict",
            "You can't add the same glider twice.",
        )),
        Err(other) => {
            error!("Could not create glider: {:?}", other);
            Err(RocketError::new(
                Status::InternalServerError,
                "InternalServerError",
                "Internal server error",
            ))
        }
    }
}

#[post("/gliders", rank = 2)]
pub fn add_nologin() -> ApiError {
    ApiError::MissingAuthentication
}

#[post("/gliders/<id>", data = "<data>")]
pub async fn edit(
    user: auth::AuthUser,
    database: data::Database,
    id: i32,
    data: Json<GliderCreateUpdateForm>,
) -> Result<Status, ApiError> {
    let user = user.into_inner();

    // Get glider (returns NotFound if it doesn't belong to the user)
    let mut glider = load_owned_glider(&database, &user, id).await?;

    // Update model
    let GliderCreateUpdateForm {
        manufacturer,
        model,
        since,
        until,
        source,
        cost,
        comment,
        check_interval_months,
    } = data.into_inner();
    let check_interval_months = validate_interval(check_interval_months)?;
    let (since, until) = parse_date_range(since, until)?;
    glider.manufacturer = manufacturer;
    glider.model = model;
    glider.since = since;
    glider.until = until;
    glider.source = source;
    glider.cost = cost;
    glider.comment = comment;
    glider.check_interval_months = check_interval_months;

    // Update database
    database.run(move |db| data::update_glider(db, &glider)).await;
    Ok(Status::NoContent)
}

#[post("/gliders/<id>", rank = 2)]
#[allow(unused_variables)]
pub fn edit_nologin(id: i32) -> ApiError {
    ApiError::MissingAuthentication
}

#[delete("/gliders/<id>")]
pub async fn delete(user: auth::AuthUser, database: data::Database, id: i32) -> Result<Status, Status> {
    let user = user.into_inner();

    // Get data
    let glider = match database
        .run(move |db| data::get_glider_with_stats_by_id(db, id))
        .await
    {
        Some(location) => location,
        None => return Err(Status::NotFound),
    };

    // Ownership check (don't reveal whether the glider exists)
    if glider.user_id != user.id {
        return Err(Status::NotFound);
    }

    // Ensure that no related flights exist
    if glider.flights > 0 {
        return Err(Status::Conflict);
    }

    // Delete database entry
    database
        .run(move |db| data::delete_glider_by_id(db, id))
        .await
        .map(|()| {
            log::info!("Deleted glider with ID {}", id);
            Status::NoContent
        })
        .map_err(|e| {
            log::error!("Could not delete glider with ID {}: {}", id, e);
            Status::InternalServerError
        })
}

#[delete("/gliders/<id>", rank = 2)]
#[allow(unused_variables)]
pub fn delete_nologin(id: i32) -> ApiError {
    ApiError::MissingAuthentication
}

#[get("/gliders/<id>")]
pub async fn get(
    user: auth::AuthUser,
    database: data::Database,
    id: i32,
) -> Result<Json<ApiGliderDetails>, ApiError> {
    let user = user.into_inner();
    let glider = load_owned_glider(&database, &user, id).await?;
    let glider_with_stats = database
        .run(move |db| data::get_glider_with_stats_by_id(db, glider.id))
        .await
        .ok_or(ApiError::NotFound)?;
    let checks = database.run(move |db| data::get_glider_checks(db, id)).await;
    Ok(Json(ApiGliderDetails {
        glider: glider_with_stats.into(),
        checks: checks.into_iter().map(Into::into).collect(),
    }))
}

#[get("/gliders/<id>", rank = 2)]
#[allow(unused_variables)]
pub fn get_nologin(id: i32) -> ApiError {
    ApiError::MissingAuthentication
}

#[post("/gliders/<id>/checks", data = "<data>")]
pub async fn add_check(
    user: auth::AuthUser,
    database: data::Database,
    id: i32,
    data: Json<MaintenanceEntryForm>,
) -> Result<Status, ApiError> {
    let user = user.into_inner();
    let glider = load_owned_glider(&database, &user, id).await?;
    let entry = data.into_inner().validate(true)?;
    let new_check = NewGliderCheck {
        glider_id: glider.id,
        date: entry.date,
        description: entry.description.unwrap_or_default(),
    };
    let report = match entry.report {
        data::ReportUpdate::Replace(bytes) => Some(bytes),
        _ => None,
    };
    database
        .run(move |db| data::create_glider_check(db, new_check, report))
        .await
        .map_err(internal_error)?;
    log::info!("Created check for glider {}", id);
    Ok(Status::Created)
}

#[post("/gliders/<id>/checks", rank = 2)]
#[allow(unused_variables)]
pub fn add_check_nologin(id: i32) -> ApiError {
    ApiError::MissingAuthentication
}

#[post("/gliders/<id>/checks/<check_id>", data = "<data>")]
pub async fn edit_check(
    user: auth::AuthUser,
    database: data::Database,
    id: i32,
    check_id: i32,
    data: Json<MaintenanceEntryForm>,
) -> Result<Status, ApiError> {
    let user = user.into_inner();
    let mut check = load_owned_check(&database, &user, id, check_id).await?;
    let entry = data.into_inner().validate(true)?;
    check.date = entry.date;
    check.description = entry.description.unwrap_or_default();
    let report = entry.report;
    database
        .run(move |db| data::update_glider_check(db, &check, report))
        .await
        .map_err(internal_error)?;
    Ok(Status::NoContent)
}

#[post("/gliders/<id>/checks/<check_id>", rank = 2)]
#[allow(unused_variables)]
pub fn edit_check_nologin(id: i32, check_id: i32) -> ApiError {
    ApiError::MissingAuthentication
}

#[delete("/gliders/<id>/checks/<check_id>")]
pub async fn delete_check(
    user: auth::AuthUser,
    database: data::Database,
    id: i32,
    check_id: i32,
) -> Result<Status, ApiError> {
    let user = user.into_inner();
    let check = load_owned_check(&database, &user, id, check_id).await?;
    database
        .run(move |db| data::delete_glider_check(db, &check))
        .await
        .map_err(internal_error)?;
    log::info!("Deleted glider check with ID {}", check_id);
    Ok(Status::NoContent)
}

#[delete("/gliders/<id>/checks/<check_id>", rank = 2)]
#[allow(unused_variables)]
pub fn delete_check_nologin(id: i32, check_id: i32) -> ApiError {
    ApiError::MissingAuthentication
}

#[get("/gliders/<id>/checks/<check_id>/report")]
pub async fn check_report(
    user: auth::AuthUser,
    database: data::Database,
    id: i32,
    check_id: i32,
) -> Result<FileAttachment, ApiError> {
    let user = user.into_inner();
    let check = load_owned_check(&database, &user, id, check_id).await?;
    let data = database
        .run(move |db| data::get_glider_check_report(db, check.id))
        .await
        .ok_or(ApiError::NotFound)?;
    Ok(FileAttachment::new(
        data,
        ContentType::PDF,
        format!("glider-check-{}.pdf", check_id),
    ))
}

#[get("/gliders/<id>/checks/<check_id>/report", rank = 2)]
#[allow(unused_variables)]
pub fn check_report_nologin(id: i32, check_id: i32) -> ApiError {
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
        add_check,
        add_check_nologin,
        edit_check,
        edit_check_nologin,
        delete_check,
        delete_check_nologin,
        check_report,
        check_report_nologin,
    ]
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use chrono::{NaiveDate, Utc};
    use rocket::{self, http::ContentType, local::blocking::Client};

    use crate::{
        models::NewFlight,
        test_utils::{make_test_config, DbTestContext},
    };

    use super::*;

    /// Create a new test client. Cookie tracking is disabled.
    fn make_client() -> Client {
        let app = rocket::custom(make_test_config())
            .attach(data::Database::fairing())
            .mount("/", api_routes());
        Client::untracked(app).expect("valid rocket instance")
    }

    #[test]
    fn add_glider_constraints() {
        let ctx = DbTestContext::new();
        let client = make_client();

        // No gliders
        let g = data::get_gliders_for_user(&mut ctx.force_get_conn(), &ctx.testuser1.user);
        assert_eq!(g.len(), 0);

        macro_rules! add_glider {
            ($body:expr, $cookie:expr) => {
                client
                    .post("/gliders")
                    .header(ContentType::JSON)
                    .body($body)
                    .private_cookie($cookie)
                    .cookie(ctx.username_cookie())
                    .dispatch()
            };
        }

        // Add glider
        let resp = add_glider!(
            r#"{"manufacturer": "Advance", "model": "Epsilon 8"}"#,
            ctx.auth_cookie_user1()
        );
        assert_eq!(resp.status(), Status::Created);

        // Verify database
        let g = data::get_gliders_for_user(&mut ctx.force_get_conn(), &ctx.testuser1.user);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].manufacturer, "Advance");
        assert_eq!(g[0].model, "Epsilon 8");

        // Cannot add a glider twice
        let resp = add_glider!(
            r#"{"manufacturer": "Advance", "model": "Epsilon 8"}"#,
            ctx.auth_cookie_user1()
        );
        assert_eq!(resp.status(), Status::Conflict);
        assert_eq!(
            data::get_gliders_for_user(&mut ctx.force_get_conn(), &ctx.testuser1.user).len(),
            1,
        );

        // ...but another user can!
        assert_eq!(
            data::get_gliders_for_user(&mut ctx.force_get_conn(), &ctx.testuser2.user).len(),
            0,
        );
        let resp = add_glider!(
            r#"{"manufacturer": "Advance", "model": "Epsilon 8"}"#,
            ctx.auth_cookie_user2()
        );
        assert_eq!(resp.status(), Status::Created);
        assert_eq!(
            data::get_gliders_for_user(&mut ctx.force_get_conn(), &ctx.testuser2.user).len(),
            1,
        );
    }

    #[test]
    fn add_glider_data() {
        let ctx = DbTestContext::new();
        let client = make_client();

        // No gliders
        let g = data::get_gliders_for_user(&mut ctx.force_get_conn(), &ctx.testuser1.user);
        assert_eq!(g.len(), 0);

        macro_rules! add_glider {
            ($body:expr, $cookie:expr) => {
                client
                    .post("/gliders")
                    .header(ContentType::JSON)
                    .body($body)
                    .private_cookie($cookie)
                    .cookie(ctx.username_cookie())
                    .dispatch()
            };
        }

        // Add glider
        let resp = add_glider!(
            r#"{"manufacturer": "Ozone", "model": "Enzo 2", "since": "2019-02-03", "until": "2019-11-20", "source": "Flycenter", "cost": 3344, "comment": "Sold it to Peter."}"#,
            ctx.auth_cookie_user1()
        );
        assert_eq!(resp.status(), Status::Created);

        // Verify database
        let g = data::get_gliders_for_user(&mut ctx.force_get_conn(), &ctx.testuser1.user);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].manufacturer, "Ozone");
        assert_eq!(g[0].model, "Enzo 2");
        assert_eq!(g[0].since, Some(NaiveDate::from_ymd_opt(2019, 2, 3).unwrap()));
        assert_eq!(g[0].until, Some(NaiveDate::from_ymd_opt(2019, 11, 20).unwrap()));
        assert_eq!(g[0].source, Some("Flycenter".into()));
        assert_eq!(g[0].cost, Some(3344));
        assert_eq!(g[0].comment, Some("Sold it to Peter.".into()));
    }

    #[test]
    fn get_gliders_with_stats() {
        let ctx = DbTestContext::new();
        let client = make_client();

        macro_rules! add_glider {
            ($body:expr, $cookie:expr) => {
                client
                    .post("/gliders")
                    .header(ContentType::JSON)
                    .body($body)
                    .private_cookie($cookie)
                    .cookie(ctx.username_cookie())
                    .dispatch()
            };
        }
        macro_rules! get_gliders {
            ($cookie:expr) => {
                client
                    .get("/gliders")
                    .private_cookie($cookie)
                    .cookie(ctx.username_cookie())
                    .dispatch()
            };
        }

        // No gliders
        let resp = get_gliders!(ctx.auth_cookie_user1());
        assert_eq!(resp.status(), Status::Ok);
        assert_eq!(resp.into_json::<ApiGliders>().unwrap().gliders.len(), 0);

        // Add gliders
        let resp = add_glider!(r#"{"manufacturer": "A", "model": "1"}"#, ctx.auth_cookie_user1());
        assert_eq!(resp.status(), Status::Created);

        // One glider, no flights
        let resp = get_gliders!(ctx.auth_cookie_user1());
        let gliders = resp.into_json::<ApiGliders>().unwrap().gliders;
        assert_eq!(gliders.len(), 1);
        assert_eq!(gliders[0].manufacturer, "A");
        assert_eq!(gliders[0].model, "1");
        assert_eq!(gliders[0].stats.flights, 0);
        assert_eq!(gliders[0].stats.seconds, 0);
        assert!(gliders[0].stats.seconds_complete);

        // Add two flights with launch/landing time
        data::create_flight(
            &mut ctx.force_get_conn(),
            &NewFlight {
                user_id: ctx.testuser1.user.id,
                ..Default::default()
            },
            None,
        );
        let t1 = Utc::now() - Duration::from_secs(3600);
        for i in [0, 1] {
            data::create_flight(
                &mut ctx.force_get_conn(),
                &NewFlight {
                    user_id: ctx.testuser1.user.id,
                    glider_id: Some(gliders[0].id),
                    launch_time: Some(t1 + Duration::from_secs(i * 600)),
                    landing_time: Some(t1 + Duration::from_secs(i * 600 + 400)),
                    ..Default::default()
                },
                None,
            );
        }
        let resp = get_gliders!(ctx.auth_cookie_user1());
        let gliders = resp.into_json::<ApiGliders>().unwrap().gliders;
        assert_eq!(gliders.len(), 1);
        assert_eq!(gliders[0].stats.flights, 2);
        assert_eq!(gliders[0].stats.seconds, 800);
        assert!(gliders[0].stats.seconds_complete);

        // Add a flight without launch/landing time
        data::create_flight(
            &mut ctx.force_get_conn(),
            &NewFlight {
                user_id: ctx.testuser1.user.id,
                glider_id: Some(gliders[0].id),
                ..Default::default()
            },
            None,
        );
        let resp = get_gliders!(ctx.auth_cookie_user1());
        let gliders = resp.into_json::<ApiGliders>().unwrap().gliders;
        assert_eq!(gliders.len(), 1);
        assert_eq!(gliders[0].stats.flights, 3);
        assert_eq!(gliders[0].stats.seconds, 800);
        assert!(!gliders[0].stats.seconds_complete);
    }

    /// Add a glider for user 1 via API and return its ID.
    fn add_test_glider(client: &Client, ctx: &DbTestContext) -> i32 {
        let resp = client
            .post("/gliders")
            .header(ContentType::JSON)
            .body(r#"{"manufacturer": "Gin", "model": "Bonanza 3", "checkIntervalMonths": 12}"#)
            .private_cookie(ctx.auth_cookie_user1())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.status(), Status::Created);
        data::get_gliders_for_user(&mut ctx.force_get_conn(), &ctx.testuser1.user)[0].id
    }

    fn pdf_base64(content: &[u8]) -> String {
        use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
        URL_SAFE_NO_PAD.encode(content)
    }

    #[test]
    fn glider_checks_crud() {
        let ctx = DbTestContext::new();
        let client = make_client();
        let glider_id = add_test_glider(&client, &ctx);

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
        macro_rules! get_details {
            () => {
                client
                    .get(format!("/gliders/{}", glider_id))
                    .private_cookie(ctx.auth_cookie_user1())
                    .cookie(ctx.username_cookie())
                    .dispatch()
                    .into_json::<ApiGliderDetails>()
                    .unwrap()
            };
        }

        // Interval stored
        let details = get_details!();
        assert_eq!(details.glider.check_interval_months, Some(12));
        assert!(details.glider.last_check.is_none());
        assert!(details.checks.is_empty());

        // Add checks, one with a PDF report
        let pdf = b"%PDF-1.7 hello".to_vec();
        let url = format!("/gliders/{}/checks", glider_id);
        let resp = post!(
            &url,
            format!(
                r#"{{"date": "2024-05-01", "description": "Trim check", "reportData": "{}"}}"#,
                pdf_base64(&pdf)
            ),
            ctx.auth_cookie_user1()
        );
        assert_eq!(resp.status(), Status::Created);
        let resp = post!(
            &url,
            r#"{"date": "2022-03-10", "description": "Full check"}"#,
            ctx.auth_cookie_user1()
        );
        assert_eq!(resp.status(), Status::Created);

        // Invalid: non-PDF report, empty description, bad date
        for body in [
            format!(
                r#"{{"date": "2024-05-01", "description": "x", "reportData": "{}"}}"#,
                pdf_base64(b"not a pdf")
            ),
            r#"{"date": "2024-05-01", "description": "  "}"#.to_string(),
            r#"{"date": "2024-13-01", "description": "x"}"#.to_string(),
        ] {
            let resp = post!(&url, body, ctx.auth_cookie_user1());
            assert_eq!(resp.status(), Status::BadRequest);
        }

        // Other user cannot add a check
        let resp = post!(
            &url,
            r#"{"date": "2024-05-01", "description": "x"}"#,
            ctx.auth_cookie_user2()
        );
        assert_eq!(resp.status(), Status::NotFound);

        // Details: newest first, last check set
        let details = get_details!();
        assert_eq!(details.glider.last_check.as_deref(), Some("2024-05-01"));
        assert_eq!(details.checks.len(), 2);
        assert_eq!(details.checks[0].date, "2024-05-01");
        assert!(details.checks[0].has_report);
        assert!(!details.checks[1].has_report);
        let check_id = details.checks[0].id;
        let other_check_id = details.checks[1].id;

        // Download report
        let report_url = format!("/gliders/{}/checks/{}/report", glider_id, check_id);
        let resp = client
            .get(&report_url)
            .private_cookie(ctx.auth_cookie_user1())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.status(), Status::Ok);
        assert_eq!(resp.content_type(), Some(ContentType::PDF));
        assert_eq!(resp.into_bytes().unwrap(), pdf);

        // Other user cannot download report
        let resp = client
            .get(&report_url)
            .private_cookie(ctx.auth_cookie_user2())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.status(), Status::NotFound);

        // Check under wrong glider ID is not found
        let resp = client
            .get(format!(
                "/gliders/{}/checks/{}/report",
                glider_id + 1000,
                check_id
            ))
            .private_cookie(ctx.auth_cookie_user1())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.status(), Status::NotFound);

        // Edit without report fields keeps report
        let edit_url = format!("/gliders/{}/checks/{}", glider_id, check_id);
        let resp = post!(
            &edit_url,
            r#"{"date": "2024-05-02", "description": "Trim + porosity"}"#,
            ctx.auth_cookie_user1()
        );
        assert_eq!(resp.status(), Status::NoContent);
        let details = get_details!();
        assert_eq!(details.checks[0].description.as_deref(), Some("Trim + porosity"));
        assert!(details.checks[0].has_report);

        // Edit with removeReport removes it
        let resp = post!(
            &edit_url,
            r#"{"date": "2024-05-02", "description": "Trim", "removeReport": true}"#,
            ctx.auth_cookie_user1()
        );
        assert_eq!(resp.status(), Status::NoContent);
        assert!(!get_details!().checks[0].has_report);

        // Delete check
        let resp = client
            .delete(format!("/gliders/{}/checks/{}", glider_id, other_check_id))
            .private_cookie(ctx.auth_cookie_user1())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.status(), Status::NoContent);
        assert_eq!(get_details!().checks.len(), 1);

        // Deleting the glider cascades to its checks
        let resp = client
            .delete(format!("/gliders/{}", glider_id))
            .private_cookie(ctx.auth_cookie_user1())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.status(), Status::NoContent);
        assert!(data::get_glider_checks(&mut ctx.force_get_conn(), glider_id).is_empty());
    }

    #[test]
    fn glider_stats_not_affected_by_checks() {
        let ctx = DbTestContext::new();
        let client = make_client();
        let glider_id = add_test_glider(&client, &ctx);

        // Two flights, three checks
        let t1 = Utc::now() - Duration::from_secs(3600);
        for i in [0, 1] {
            data::create_flight(
                &mut ctx.force_get_conn(),
                &NewFlight {
                    user_id: ctx.testuser1.user.id,
                    glider_id: Some(glider_id),
                    launch_time: Some(t1 + Duration::from_secs(i * 600)),
                    landing_time: Some(t1 + Duration::from_secs(i * 600 + 400)),
                    ..Default::default()
                },
                None,
            );
        }
        for day in 1..=3 {
            data::create_glider_check(
                &mut ctx.force_get_conn(),
                NewGliderCheck {
                    glider_id,
                    date: NaiveDate::from_ymd_opt(2024, 1, day).unwrap(),
                    description: "check".into(),
                },
                None,
            )
            .unwrap();
        }

        let resp = client
            .get("/gliders")
            .private_cookie(ctx.auth_cookie_user1())
            .cookie(ctx.username_cookie())
            .dispatch();
        let gliders = resp.into_json::<ApiGliders>().unwrap().gliders;
        assert_eq!(gliders[0].stats.flights, 2);
        assert_eq!(gliders[0].stats.seconds, 800);
        assert_eq!(gliders[0].last_check.as_deref(), Some("2024-01-03"));
    }

    #[test]
    fn invalid_check_interval() {
        let ctx = DbTestContext::new();
        let client = make_client();
        let resp = client
            .post("/gliders")
            .header(ContentType::JSON)
            .body(r#"{"manufacturer": "Gin", "model": "X", "checkIntervalMonths": 0}"#)
            .private_cookie(ctx.auth_cookie_user1())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.status(), Status::BadRequest);

        // No interval by default
        let resp = client
            .post("/gliders")
            .header(ContentType::JSON)
            .body(r#"{"manufacturer": "Gin", "model": "X"}"#)
            .private_cookie(ctx.auth_cookie_user1())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.status(), Status::Created);
        let g = data::get_gliders_for_user(&mut ctx.force_get_conn(), &ctx.testuser1.user);
        assert_eq!(g[0].check_interval_months, None);
    }

    #[test]
    fn glider_validation_and_ownership() {
        let ctx = DbTestContext::new();
        let client = make_client();
        let glider_id = add_test_glider(&client, &ctx);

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

        // Invalid data is rejected on create and edit
        let edit_url = format!("/gliders/{}", glider_id);
        for body in [
            r#"{"manufacturer": "Gin", "model": "Y", "checkIntervalMonths": 241}"#,
            r#"{"manufacturer": "Gin", "model": "Y", "since": "yesterday"}"#,
            r#"{"manufacturer": "Gin", "model": "Y", "since": "2021-01-01", "until": "2020-01-01"}"#,
        ] {
            assert_eq!(
                post!("/gliders", body, ctx.auth_cookie_user1()).status(),
                Status::BadRequest
            );
            assert_eq!(
                post!(&edit_url, body, ctx.auth_cookie_user1()).status(),
                Status::BadRequest
            );
        }

        // Empty dates are accepted
        let resp = post!(
            &edit_url,
            r#"{"manufacturer": "Gin", "model": "Bonanza 3", "since": "", "until": ""}"#,
            ctx.auth_cookie_user1()
        );
        assert_eq!(resp.status(), Status::NoContent);

        // Other users get 404 on edit and delete
        let resp = post!(
            &edit_url,
            r#"{"manufacturer": "Hacked", "model": "X"}"#,
            ctx.auth_cookie_user2()
        );
        assert_eq!(resp.status(), Status::NotFound);
        let resp = client
            .delete(&edit_url)
            .private_cookie(ctx.auth_cookie_user2())
            .cookie(ctx.username_cookie())
            .dispatch();
        assert_eq!(resp.status(), Status::NotFound);
        let g = data::get_gliders_for_user(&mut ctx.force_get_conn(), &ctx.testuser1.user);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].manufacturer, "Gin");
    }
}
