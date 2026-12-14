//! When and from what the website was built, for its footer.
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Default)]
pub struct BuildInfo {
    /// Like `2026-12-14`, in UTC.
    pub date: String,
    /// The commit of the workspace, if it is a git repository.
    pub commit: Option<String>,
    pub branch: Option<String>,
    /// The workspace had changes that were not committed.
    pub local_changes: bool,
}

impl BuildInfo {
    pub fn now(root: &Path) -> Self {
        let git = |args: &[&str]| {
            Command::new("git")
                .current_dir(root)
                .args(args)
                .output()
                .ok()
                .filter(|output| output.status.success())
                .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        };
        let days = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs() / 86_400) as i64;
        Self {
            date: civil_date(days),
            commit: git(&["rev-parse", "HEAD"]).filter(|commit| !commit.is_empty()),
            branch: git(&["rev-parse", "--abbrev-ref", "HEAD"]).filter(|branch| !branch.is_empty() && branch != "HEAD"),
            local_changes: git(&["status", "--porcelain"]).is_some_and(|status| !status.is_empty()),
        }
    }

    /// The first characters of the commit, like git shows it.
    pub fn short_commit(&self) -> Option<&str> {
        self.commit.as_deref().map(|commit| &commit[..commit.len().min(8)])
    }
}

/// `year-month-day` of a number of days since 1970-01-01 (Howard Hinnant's `civil_from_days`).
fn civil_date(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::civil_date;

    #[test]
    fn dates() {
        assert_eq!(civil_date(0), "1970-01-01");
        assert_eq!(civil_date(11_016), "2000-02-29");
        assert_eq!(civil_date(20_801), "2026-12-14");
    }
}
