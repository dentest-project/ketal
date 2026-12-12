use super::PropertyType;
use chrono::{DateTime, NaiveDate, NaiveDateTime};

const DATETIME_FORMATS: [&str; 4] = [
    "%Y-%m-%dT%H:%M:%S%.f",
    "%Y-%m-%d %H:%M:%S%.f",
    "%Y-%m-%dT%H:%M",
    "%Y-%m-%d %H:%M",
];

pub(crate) fn is_exact_date(value: &str) -> bool {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .is_ok_and(|date| date.format("%Y-%m-%d").to_string() == value)
}

pub(crate) fn datetime(value: &str) -> Option<NaiveDateTime> {
    if let Ok(moment) = DateTime::parse_from_rfc3339(value) {
        return Some(moment.naive_utc());
    }
    if is_exact_date(value) {
        return NaiveDate::parse_from_str(value, "%Y-%m-%d")
            .ok()
            .and_then(|date| date.and_hms_opt(0, 0, 0));
    }

    DATETIME_FORMATS
        .iter()
        .find_map(|format| NaiveDateTime::parse_from_str(value, format).ok())
}

pub(crate) fn is_time(value: &str) -> bool {
    let groups: Vec<&str> = value.split(':').collect();

    (2..=3).contains(&groups.len())
        && groups.iter().all(|group| {
            group.len() == 2 && group.chars().all(|character| character.is_ascii_digit())
        })
}

pub(crate) fn is_decimal(value: &str) -> bool {
    let unsigned = value.strip_prefix('-').unwrap_or(value);
    let (whole, fraction) = match unsigned.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (unsigned, None),
    };
    let digits =
        |part: &str| !part.is_empty() && part.chars().all(|character| character.is_ascii_digit());

    digits(whole) && fraction.is_none_or(digits)
}

pub(crate) fn is_storable_decimal(value: &str) -> bool {
    is_decimal(value) && whole_digits(value) <= 14 && scale(value) <= 6
}

pub(crate) fn decimal(value: &str) -> Option<f64> {
    is_decimal(value).then(|| value.parse().ok()).flatten()
}

pub(crate) fn precision(value: &str) -> usize {
    value
        .chars()
        .filter(|character| character.is_ascii_digit())
        .count()
}

pub(crate) fn scale(value: &str) -> usize {
    value
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len())
}

fn whole_digits(value: &str) -> usize {
    precision(value) - scale(value)
}

pub(crate) fn canonical_decimal(value: String) -> String {
    if !is_decimal(&value) || !value.contains('.') {
        return value;
    }

    value.trim_end_matches('0').trim_end_matches('.').to_owned()
}

pub(crate) fn is_valid(property_type: PropertyType, value: &str) -> bool {
    match property_type {
        PropertyType::Date => is_exact_date(value),
        PropertyType::Datetime => datetime(value).is_some(),
        PropertyType::Time => is_time(value),
        _ => false,
    }
}

pub(crate) fn name_of(property_type: PropertyType) -> &'static str {
    match property_type {
        PropertyType::Boolean => "boolean",
        PropertyType::Date => "date",
        PropertyType::Datetime => "datetime",
        PropertyType::Decimal => "decimal",
        PropertyType::Integer => "integer",
        PropertyType::String => "string",
        PropertyType::Text => "text",
        PropertyType::Time => "time",
        PropertyType::Uuid => "UUID",
    }
}
