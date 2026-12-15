//! The page's local time for the top bar.

/// The page's clock.
pub struct Clock;

impl Clock {
    /// The page's local time, `Tue 14 Oct 10:52`.
    pub fn now() -> String {
        const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let date = js_sys::Date::new_0();
        format!(
            "{} {} {} {:02}:{:02}",
            DAYS[date.get_day() as usize % 7],
            date.get_date(),
            MONTHS[date.get_month() as usize % 12],
            date.get_hours(),
            date.get_minutes(),
        )
    }
}
