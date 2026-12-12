use super::PropertyValue;
use crate::business::entities::domain_entity::{
    ConstraintKind, DomainProperty, PropertyConstraint, PropertyType, StringFormat,
    temporal::{self, name_of},
};
use regex::RegexBuilder;
use std::{
    cmp::Ordering,
    net::{Ipv4Addr, Ipv6Addr},
};
use url::Url;
use uuid::Uuid;

#[derive(PartialEq, Eq)]
enum Slot {
    String,
    Integer,
    Decimal,
    Boolean,
}

pub(super) fn violations_of(property: &DomainProperty, value: &PropertyValue) -> Vec<String> {
    let name = &property.name;
    let filled: Vec<Slot> = [
        (Slot::String, value.string_value.is_some()),
        (Slot::Integer, value.integer_value.is_some()),
        (Slot::Decimal, value.decimal_value.is_some()),
        (Slot::Boolean, value.boolean_value.is_some()),
    ]
    .into_iter()
    .filter_map(|(slot, is_filled)| is_filled.then_some(slot))
    .collect();
    let [slot] = filled.as_slice() else {
        return vec![format!(
            "The \"{name}\" property expects exactly one typed value."
        )];
    };
    let expected = match property.kind {
        PropertyType::Boolean => Slot::Boolean,
        PropertyType::Integer => Slot::Integer,
        PropertyType::Decimal => Slot::Decimal,
        _ => Slot::String,
    };
    if *slot != expected {
        return vec![format!(
            "The \"{name}\" property expects a {} value.",
            name_of(property.kind)
        )];
    }

    let mut violations: Vec<String> = type_violation(property, value).into_iter().collect();
    violations.extend(
        property
            .constraints
            .iter()
            .filter_map(|constraint| constraint_violation(property, constraint, value)),
    );

    violations
}

fn type_violation(property: &DomainProperty, value: &PropertyValue) -> Option<String> {
    let name = &property.name;
    let text = value.string_value.as_deref().unwrap_or_default();

    match property.kind {
        PropertyType::Decimal
            if !value
                .decimal_value
                .as_deref()
                .is_some_and(temporal::is_decimal) =>
        {
            Some(format!(
                "The \"{name}\" property must contain a valid decimal value."
            ))
        }
        PropertyType::Date if !temporal::is_exact_date(text) => Some(format!(
            "The \"{name}\" property must contain a valid date formatted as YYYY-MM-DD."
        )),
        PropertyType::Datetime if temporal::datetime(text).is_none() => Some(format!(
            "The \"{name}\" property must contain a valid datetime value."
        )),
        PropertyType::Time if !temporal::is_time(text) => Some(format!(
            "The \"{name}\" property must contain a valid time value."
        )),
        PropertyType::Uuid if !is_uuid(text) => Some(format!(
            "The \"{name}\" property must contain a valid UUID."
        )),
        _ => None,
    }
}

fn constraint_violation(
    property: &DomainProperty,
    constraint: &PropertyConstraint,
    value: &PropertyValue,
) -> Option<String> {
    let name = &property.name;
    let text = value.string_value.as_deref().unwrap_or_default();
    let length = i64::try_from(text.chars().count()).unwrap_or(i64::MAX);
    let limit = constraint.integer_value.map(i64::from);
    let digits = |count: usize| i64::try_from(count).unwrap_or(i64::MAX);

    match constraint.kind {
        ConstraintKind::Format => constraint
            .format
            .filter(|format| !matches_format(*format, text))
            .map(|format| {
                format!(
                    "The \"{name}\" property must match the \"{}\" format.",
                    format_name(format)
                )
            }),
        ConstraintKind::MinLength => limit.filter(|limit| length < *limit).map(|limit| {
            format!("The \"{name}\" property must contain at least {limit} characters.")
        }),
        ConstraintKind::MaxLength => limit.filter(|limit| length > *limit).map(|limit| {
            format!("The \"{name}\" property must contain at most {limit} characters.")
        }),
        ConstraintKind::Pattern => constraint
            .string_value
            .as_deref()
            .filter(|pattern| !matches_pattern(pattern, text))
            .map(|_| format!("The \"{name}\" property must match the configured pattern.")),
        ConstraintKind::Min => (compare(property.kind, constraint, value) == Some(Ordering::Less))
            .then(|| format!("The \"{name}\" property is lower than the configured minimum.")),
        ConstraintKind::Max => (compare(property.kind, constraint, value)
            == Some(Ordering::Greater))
        .then(|| format!("The \"{name}\" property is higher than the configured maximum.")),
        ConstraintKind::Precision => value
            .decimal_value
            .as_deref()
            .zip(limit)
            .filter(|(decimal, limit)| digits(temporal::precision(decimal)) > *limit)
            .map(|(_, limit)| {
                format!("The \"{name}\" property must contain at most {limit} digits.")
            }),
        ConstraintKind::Scale => value
            .decimal_value
            .as_deref()
            .zip(limit)
            .filter(|(decimal, limit)| digits(temporal::scale(decimal)) > *limit)
            .map(|(_, limit)| {
                format!("The \"{name}\" property must contain at most {limit} decimal places.")
            }),
    }
}

fn compare(
    property_type: PropertyType,
    constraint: &PropertyConstraint,
    value: &PropertyValue,
) -> Option<Ordering> {
    match property_type {
        PropertyType::Integer => Some(value.integer_value?.cmp(&constraint.integer_value?)),
        PropertyType::Decimal => temporal::decimal(value.decimal_value.as_deref()?)?
            .partial_cmp(&temporal::decimal(constraint.decimal_value.as_deref()?)?),
        PropertyType::Date | PropertyType::Time => Some(
            value
                .string_value
                .as_deref()?
                .cmp(constraint.string_value.as_deref()?),
        ),
        PropertyType::Datetime => Some(
            temporal::datetime(value.string_value.as_deref()?)?
                .cmp(&temporal::datetime(constraint.string_value.as_deref()?)?),
        ),
        _ => None,
    }
}

fn matches_pattern(pattern: &str, text: &str) -> bool {
    let (expression, modifiers) = delimited(pattern).unwrap_or((pattern, ""));
    let mut builder = RegexBuilder::new(expression);
    for modifier in modifiers.chars() {
        match modifier {
            'i' => builder.case_insensitive(true),
            'm' => builder.multi_line(true),
            's' => builder.dot_matches_new_line(true),
            'x' => builder.ignore_whitespace(true),
            'U' => builder.swap_greed(true),
            'u' | 'D' => &mut builder,
            _ => return false,
        };
    }

    builder.build().is_ok_and(|regex| regex.is_match(text))
}

fn delimited(pattern: &str) -> Option<(&str, &str)> {
    let opening = pattern.chars().next()?;
    if opening.is_alphanumeric() || opening == '\\' || opening.is_whitespace() {
        return None;
    }
    let closing = match opening {
        '(' => ')',
        '{' => '}',
        '[' => ']',
        '<' => '>',
        other => other,
    };
    let body = &pattern[opening.len_utf8()..];
    let end = body.rfind(closing)?;

    Some((&body[..end], &body[end + closing.len_utf8()..]))
}

fn matches_format(format: StringFormat, text: &str) -> bool {
    match format {
        StringFormat::CountryCode => {
            text.chars().count() == 2
                && text
                    .chars()
                    .all(|character| character.is_ascii_alphabetic())
        }
        StringFormat::Email => is_email(text),
        StringFormat::Ipv4 => text.parse::<Ipv4Addr>().is_ok(),
        StringFormat::Ipv6 => text.parse::<Ipv6Addr>().is_ok(),
        StringFormat::Phone => {
            let digits_and_signs = text.strip_prefix('+').unwrap_or(text);
            (6..=30).contains(&digits_and_signs.chars().count())
                && digits_and_signs.chars().all(|character| {
                    character.is_ascii_digit()
                        || "().- ".contains(character)
                        || character.is_whitespace()
                })
        }
        StringFormat::Slug => {
            !text.is_empty()
                && text.split('-').all(|word| {
                    !word.is_empty()
                        && word.chars().all(|character| {
                            character.is_ascii_lowercase() || character.is_ascii_digit()
                        })
                })
        }
        StringFormat::Uri | StringFormat::Url => Url::parse(text)
            .is_ok_and(|url| url.has_host() || matches!(url.scheme(), "mailto" | "news" | "file")),
        StringFormat::Uuid => is_uuid(text),
    }
}

fn is_email(text: &str) -> bool {
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    let labels: Vec<&str> = domain.split('.').collect();

    !local.is_empty()
        && local.len() <= 64
        && !local.starts_with('.')
        && !local.ends_with('.')
        && !local.contains("..")
        && local.chars().all(|character| {
            character.is_ascii_alphanumeric() || "!#$%&'*+/=?^_`{|}~.-".contains(character)
        })
        && labels.len() >= 2
        && labels.iter().all(|label| {
            !label.is_empty()
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || character == '-')
        })
}

fn is_uuid(text: &str) -> bool {
    text.len() == 36 && Uuid::parse_str(text).is_ok()
}

fn format_name(format: StringFormat) -> &'static str {
    match format {
        StringFormat::CountryCode => "country_code",
        StringFormat::Email => "email",
        StringFormat::Ipv4 => "ipv4",
        StringFormat::Ipv6 => "ipv6",
        StringFormat::Phone => "phone",
        StringFormat::Slug => "slug",
        StringFormat::Uri => "uri",
        StringFormat::Url => "url",
        StringFormat::Uuid => "uuid",
    }
}
