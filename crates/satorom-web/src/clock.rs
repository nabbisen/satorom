//! What day it is.

use time::macros::offset;
use time::{Date, OffsetDateTime};

#[cfg(test)]
mod tests;

/// Tells the date of today.
///
/// Whether a piece of information is still fresh depends on the day on
/// which it is read. The site serves places in Japan, so the day is the day
/// in Japan, whatever the time zone of the machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clock {
    /// The date now in Japan (UTC+9, which has no summer time).
    Japan,
    /// Always the same date: for tests and for reproducible output.
    Fixed(Date),
}

impl Clock {
    /// The date of today.
    #[must_use]
    pub fn today(self) -> Date {
        match self {
            Self::Japan => date_in_japan(OffsetDateTime::now_utc()),
            Self::Fixed(date) => date,
        }
    }
}

/// The calendar date in Japan at a moment.
fn date_in_japan(moment: OffsetDateTime) -> Date {
    moment.to_offset(offset!(+9)).date()
}
