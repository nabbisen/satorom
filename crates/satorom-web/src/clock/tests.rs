use time::macros::{date, datetime};

use super::{Clock, date_in_japan};

#[test]
fn a_fixed_clock_always_tells_the_same_date() {
    let clock = Clock::Fixed(date!(2026 - 12 - 27));
    assert_eq!(clock.today(), date!(2026 - 12 - 27));
    assert_eq!(clock.today(), clock.today());
}

#[test]
fn the_day_in_japan_starts_nine_hours_before_the_day_in_utc() {
    assert_eq!(
        date_in_japan(datetime!(2026-12-27 14:59:59 UTC)),
        date!(2026 - 12 - 27)
    );
    assert_eq!(
        date_in_japan(datetime!(2026-12-27 15:00:00 UTC)),
        date!(2026 - 12 - 28)
    );
    assert_eq!(
        date_in_japan(datetime!(2026-12-31 20:00:00 UTC)),
        date!(2027 - 01 - 01)
    );
    // The zone in which the moment is written does not matter.
    assert_eq!(
        date_in_japan(datetime!(2026-12-27 23:30:00 -8)),
        date!(2026 - 12 - 28)
    );
}

#[test]
fn the_running_clock_tells_a_date_of_the_present() {
    let today = Clock::Japan.today();
    assert!(today >= date!(2026 - 01 - 01), "{today}");
}
