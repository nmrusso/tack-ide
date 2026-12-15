use std::path::{Path, PathBuf};

const MILLIS_PER_DAY: i64 = 86_400_000;

/// A calendar date (proleptic Gregorian, UTC), for Codex's `YYYY/MM/DD` session folders and
/// the timestamps in its rollout files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct CivilDate {
    pub(crate) year: i64,
    pub(crate) month: u32,
    pub(crate) day: u32,
}

impl CivilDate {
    /// The UTC date of `millis` since the Unix epoch.
    pub(crate) fn of_millis(millis: i64) -> Self {
        Self::from_unix_days(millis.div_euclid(MILLIS_PER_DAY))
    }

    /// Days since 1970-01-01 → date (Howard Hinnant's `civil_from_days`).
    pub(crate) fn from_unix_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        Self {
            year,
            // Both are within 1..=31 / 1..=12 by construction.
            month: u32::try_from(month).unwrap_or(1),
            day: u32::try_from(day).unwrap_or(1),
        }
    }

    /// Date → days since 1970-01-01 (Howard Hinnant's `days_from_civil`); `None` when the
    /// month or day is out of range.
    pub(crate) fn to_unix_days(self) -> Option<i64> {
        if !(1..=12).contains(&self.month) || !(1..=31).contains(&self.day) {
            return None;
        }
        let month = i64::from(self.month);
        let day = i64::from(self.day);
        let year = if month <= 2 { self.year - 1 } else { self.year };
        let era = year.div_euclid(400);
        let yoe = year.rem_euclid(400);
        let mp = if month > 2 { month - 3 } else { month + 9 };
        let doy = (153 * mp + 2) / 5 + day - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        Some(era * 146_097 + doe - 719_468)
    }

    /// Its folder under `base`: `base/YYYY/MM/DD`.
    pub(crate) fn folder_in(self, base: &Path) -> PathBuf {
        base.join(format!("{:04}", self.year))
            .join(format!("{:02}", self.month))
            .join(format!("{:02}", self.day))
    }
}
