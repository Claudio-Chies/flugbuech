//! Shared types for equipment maintenance entries (glider checks, reserve repacks).

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::{data::ReportUpdate, pdf, responders::ApiError};

/// Form for creating or updating a maintenance entry.
#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceEntryForm {
    /// ISO date (e.g. 2010-11-30)
    pub date: String,
    /// What was done
    #[serde(default)]
    pub description: Option<String>,
    /// PDF report as URL-safe base64. If set, the report is added or replaced.
    #[serde(default)]
    pub report_data: Option<String>,
    /// If true, an existing report is removed. Ignored if `report_data` is set.
    #[serde(default)]
    pub remove_report: bool,
}

/// Validated maintenance entry form.
pub struct ValidatedEntry {
    pub date: NaiveDate,
    pub description: Option<String>,
    pub report: ReportUpdate,
}

impl MaintenanceEntryForm {
    /// Validate the form. If `description_required` is set, an empty
    /// description is rejected.
    pub fn validate(self, description_required: bool) -> Result<ValidatedEntry, ApiError> {
        let date = NaiveDate::parse_from_str(&self.date, "%Y-%m-%d").map_err(|_| ApiError::InvalidData {
            message: format!("Invalid date: {}", self.date),
        })?;
        let description = self
            .description
            .map(|d| d.trim().to_string())
            .filter(|d| !d.is_empty());
        if description_required && description.is_none() {
            return Err(ApiError::InvalidData {
                message: "Description must not be empty".into(),
            });
        }
        let report = match self.report_data {
            Some(base64) => ReportUpdate::Replace(
                pdf::decode_pdf(&base64).map_err(|message| ApiError::InvalidData { message })?,
            ),
            None if self.remove_report => ReportUpdate::Remove,
            None => ReportUpdate::Keep,
        };
        Ok(ValidatedEntry {
            date,
            description,
            report,
        })
    }
}

/// A maintenance entry as returned by the API.
#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ApiMaintenanceEntry {
    pub id: i32,
    /// ISO date (e.g. 2010-11-30)
    pub date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub has_report: bool,
}

/// Maximum maintenance interval in months (20 years).
pub const MAX_INTERVAL_MONTHS: i32 = 240;

/// Validate a maintenance interval in months.
pub fn validate_interval(months: Option<i32>) -> Result<Option<i32>, ApiError> {
    match months {
        Some(m) if !(1..=MAX_INTERVAL_MONTHS).contains(&m) => Err(ApiError::InvalidData {
            message: format!("Interval must be between 1 and {} months", MAX_INTERVAL_MONTHS),
        }),
        other => Ok(other),
    }
}

/// Trim a string and return `None` if it is empty.
pub fn non_empty(value: Option<String>) -> Option<String> {
    value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

/// Parse an optional ISO date (e.g. 2010-11-30). Empty strings are treated as
/// `None`, invalid dates are rejected.
pub fn parse_optional_date(value: Option<String>) -> Result<Option<NaiveDate>, ApiError> {
    match non_empty(value) {
        None => Ok(None),
        Some(value) => NaiveDate::parse_from_str(&value, "%Y-%m-%d")
            .map(Some)
            .map_err(|_| ApiError::InvalidData {
                message: format!("Invalid date: {}", value),
            }),
    }
}

/// Parse the acquisition (`since`) and retirement (`until`) dates of an
/// equipment item and ensure that `until` is not before `since`.
pub fn parse_date_range(
    since: Option<String>,
    until: Option<String>,
) -> Result<(Option<NaiveDate>, Option<NaiveDate>), ApiError> {
    let since = parse_optional_date(since)?;
    let until = parse_optional_date(until)?;
    if let (Some(since), Some(until)) = (since, until) {
        if until < since {
            return Err(ApiError::InvalidData {
                message: "Retirement date must not be before acquisition date".into(),
            });
        }
    }
    Ok((since, until))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_bounds() {
        assert_eq!(validate_interval(None).ok(), Some(None));
        assert_eq!(validate_interval(Some(1)).ok(), Some(Some(1)));
        assert_eq!(
            validate_interval(Some(MAX_INTERVAL_MONTHS)).ok(),
            Some(Some(MAX_INTERVAL_MONTHS))
        );
        assert!(validate_interval(Some(0)).is_err());
        assert!(validate_interval(Some(MAX_INTERVAL_MONTHS + 1)).is_err());
        assert!(validate_interval(Some(12_000_000)).is_err());
    }

    #[test]
    fn date_range() {
        assert_eq!(parse_date_range(None, Some("".into())).ok(), Some((None, None)));
        assert!(parse_date_range(Some("2020-01-01".into()), Some("2021-01-01".into())).is_ok());
        assert!(parse_date_range(Some("2020-01-01".into()), Some("2020-01-01".into())).is_ok());
        assert!(parse_date_range(Some("2021-01-01".into()), Some("2020-01-01".into())).is_err());
        assert!(parse_date_range(Some("yesterday".into()), None).is_err());
    }
}
