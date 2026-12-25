use jiff::{Timestamp, civil::Date, tz::TimeZone};
use serde::{Deserialize, Deserializer, de::Error};

// Chromium emits an ISO 8601 timestamp with trailing "Z", while WebKit calls
// DateComponents::fromMillisecondsSinceEpochForDate(...)->toString(), which
// formats as a date-only "YYYY-MM-DD" string:
// - https://github.com/WebKit/WebKit/blob/68717c460405b4499a2c9317aa4be7b2ded8bb80/Source/WebCore/Modules/reporting/DeprecationReportBody.cpp#L66
// - https://github.com/WebKit/WebKit/blob/68717c460405b4499a2c9317aa4be7b2ded8bb80/Source/WebCore/platform/DateComponents.cpp#L594-L604
// - https://github.com/WebKit/WebKit/blob/68717c460405b4499a2c9317aa4be7b2ded8bb80/Source/WebCore/platform/DateComponents.cpp#L771-L772
pub fn anticipated_removal_timestamp<'de, D>(deserializer: D) -> Result<Option<Timestamp>, D::Error>
where
    D: Deserializer<'de>,
{
    let Some(raw) = Option::<String>::deserialize(deserializer)? else {
        return Ok(None);
    };
    if let Ok(timestamp) = raw.parse::<Timestamp>() {
        return Ok(Some(timestamp));
    }
    if let Ok(date) = raw.parse::<Date>() {
        return date
            .at(0, 0, 0, 0)
            .to_zoned(TimeZone::UTC)
            .map(|zoned| Some(zoned.timestamp()))
            .map_err(D::Error::custom);
    }
    Err(D::Error::invalid_value(
        serde::de::Unexpected::Str(&raw),
        &"an RFC 3339 timestamp or YYYY-MM-DD date",
    ))
}
