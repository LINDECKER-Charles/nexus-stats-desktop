//! Rules on what the user can configure.

use std::ops::RangeInclusive;

use jiff::civil::Time;

use crate::domain::{AlertTrigger, Settings, VideoCounts};
use crate::error::{CoreError, CoreResult};

const SYNC_INTERVAL_MINUTES: RangeInclusive<u32> = 15..=720;
/// Counters are stored as signed 64-bit integers.
const TARGET: RangeInclusive<u64> = 1..=i64::MAX as u64;

/// Beyond it, `JavaScript` loses the units.
const MAX_TYPED_COUNT: u64 = 1 << 53;
const MAX_LABEL_CHARS: usize = 200;

pub fn settings(settings: &Settings) -> CoreResult<()> {
    if !SYNC_INTERVAL_MINUTES.contains(&settings.sync_interval_minutes) {
        return Err(CoreError::InvalidInput(format!(
            "the synchronisation interval must be between {} and {} minutes",
            SYNC_INTERVAL_MINUTES.start(),
            SYNC_INTERVAL_MINUTES.end()
        )));
    }
    digest_time(&settings.daily_digest_time).map(drop)
}

/// `HH:MM`, on 24 hours and with both digits.
pub fn digest_time(text: &str) -> CoreResult<Time> {
    Time::strptime("%H:%M", text)
        .ok()
        .filter(|time| time.strftime("%H:%M").to_string() == text)
        .ok_or_else(|| CoreError::InvalidInput(format!("'{text}' is not a time written HH:MM")))
}

pub fn alert_trigger(trigger: &AlertTrigger) -> CoreResult<()> {
    let target = match trigger {
        AlertTrigger::DailyGain { threshold, .. } => *threshold,
        AlertTrigger::TotalReached { value, .. } => *value,
        AlertTrigger::NewEndorsement | AlertTrigger::Milestone { .. } => return Ok(()),
    };
    if TARGET.contains(&target) {
        Ok(())
    } else {
        Err(CoreError::InvalidInput(
            "the target of an alert must be at least 1".to_owned(),
        ))
    }
}

/// A number read by the user on the page of a mod, a video or an account.
pub fn typed_count(count: u64) -> CoreResult<()> {
    if count > MAX_TYPED_COUNT {
        return Err(CoreError::InvalidInput(format!(
            "a counter cannot exceed {MAX_TYPED_COUNT}"
        )));
    }
    Ok(())
}

pub fn video_counts(counts: &VideoCounts) -> CoreResult<()> {
    [counts.views, counts.likes, counts.comments]
        .into_iter()
        .flatten()
        .try_for_each(typed_count)
}

/// Name of an account or title of a video, without the spaces around.
pub fn label(text: &str) -> CoreResult<String> {
    let text = text.trim();
    let valid = (1..=MAX_LABEL_CHARS).contains(&text.chars().count())
        && !text.chars().any(char::is_control);
    valid.then(|| text.to_owned()).ok_or_else(|| {
        CoreError::InvalidInput(format!(
            "a title or a name takes 1 to {MAX_LABEL_CHARS} characters"
        ))
    })
}

/// The part of a text found elsewhere that can be used as a label. `None` when nothing remains.
pub fn shortened_label(text: &str) -> Option<String> {
    let text: String = text
        .trim()
        .chars()
        .filter(|character| !character.is_control())
        .take(MAX_LABEL_CHARS)
        .collect();
    label(&text).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Metric;

    #[test]
    fn checks_the_interval_and_the_digest_time() {
        let cases = [
            (15, "00:00", true),
            (720, "23:59", true),
            (14, "20:00", false),
            (721, "20:00", false),
            (30, "24:00", false),
            (30, "8:00", false),
            (30, "08:0", false),
            (30, "08:00:00", false),
            (30, " 08:00", false),
            (30, "", false),
        ];
        for (minutes, time, valid) in cases {
            let candidate = Settings {
                sync_interval_minutes: minutes,
                daily_digest_time: time.to_owned(),
                ..Settings::default()
            };
            assert_eq!(settings(&candidate).is_ok(), valid, "{minutes} {time:?}");
        }
    }

    #[test]
    fn checks_what_is_typed() {
        assert!(typed_count(0).is_ok());
        assert!(typed_count(1 << 53).is_ok());
        assert!(typed_count((1 << 53) + 1).is_err());

        assert_eq!(label("  Some title ").unwrap(), "Some title");
        assert!(label(&"é".repeat(200)).is_ok());
        for refused in ["", "   ", "two\nlines", &"é".repeat(201)] {
            assert!(label(refused).is_err(), "{refused:?}");
        }
        let long = format!(" two\nlines {}", "é".repeat(300));
        assert_eq!(shortened_label(&long).unwrap().chars().count(), 200);
        assert_eq!(shortened_label(" \n "), None);
    }

    #[test]
    fn checks_alert_targets() {
        let metric = Metric::Downloads;
        for (target, valid) in [(0, false), (1, true), (u64::MAX, false)] {
            let gain = AlertTrigger::DailyGain {
                metric,
                threshold: target,
            };
            let total = AlertTrigger::TotalReached {
                metric,
                value: target,
            };
            assert_eq!(alert_trigger(&gain).is_ok(), valid, "{target}");
            assert_eq!(alert_trigger(&total).is_ok(), valid, "{target}");
        }
        assert!(alert_trigger(&AlertTrigger::NewEndorsement).is_ok());
    }
}
