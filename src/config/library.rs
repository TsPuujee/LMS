use laravel::config::Section;
use laravel::time::civil::Date;
use laravel::time::{Dates, Timestamp, ToSpan};

/// The library's lending rules and the first librarian account.
#[derive(Debug, Clone, Section)]
pub struct Library {
    /// How many days a new loan lasts.
    #[env("LIBRARY_LOAN_DAYS", default = 14)]
    pub loan_days: i64,

    /// How many days a renewal adds.
    #[env("LIBRARY_RENEW_DAYS", default = 7)]
    pub renew_days: i64,

    /// How many open loans a member may have at once (0 means unlimited).
    #[env("LIBRARY_MAX_ACTIVE_LOANS", default = 5)]
    pub max_active_loans: i64,

    /// The library's local timezone. Due dates and "today" follow it.
    #[env("LIBRARY_TIMEZONE", default = "Asia/Ulaanbaatar")]
    pub timezone: String,

    #[env("ADMIN_NAME", default = "Номын санч")]
    pub admin_name: String,

    #[env("ADMIN_EMAIL", default = "admin@lms.local")]
    pub admin_email: String,

    #[env("ADMIN_PASSWORD", default = "password")]
    pub admin_password: String,
}

/// How many days ahead a loan counts as "due soon".
pub const DUE_SOON_DAYS: i64 = 3;

impl Library {
    /// The current settings.
    pub fn get() -> Self {
        laravel::config().section::<Library>().clone()
    }

    /// Today's date in the library's timezone.
    pub fn today(&self) -> laravel::Result<Date> {
        Ok(laravel::now().in_tz(&self.timezone)?.date())
    }

    /// The default due date for a loan issued today.
    pub fn default_due_at(&self) -> laravel::Result<Date> {
        Ok(self.today()?.plus(self.loan_days.days()))
    }

    /// Format an instant as library-local "YYYY-MM-DD HH:MM". An unknown
    /// timezone falls back to UTC.
    pub fn local_datetime(&self, at: &Timestamp) -> String {
        match at.in_tz(&self.timezone) {
            Ok(local) => local.format("%Y-%m-%d %H:%M").to_string(),
            Err(_) => at.format("%Y-%m-%d %H:%M").to_string(),
        }
    }
}

/// Format a calendar date as "YYYY-MM-DD".
pub fn ymd(date: &Date) -> String {
    date.format("%Y-%m-%d").to_string()
}
