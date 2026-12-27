//! What time it is.

/// The hour of the day, and how many days have gone by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clock {
    /// Days since the visit began.
    pub day: u32,
    /// 0 to 24.
    pub hour: f64,
    /// Minutes of the day that go by in one second. 0 stops the clock.
    pub pace: f64,
}

impl Default for Clock {
    /// Ten in the morning. A day takes 24 minutes.
    fn default() -> Clock {
        Clock {
            day: 0,
            hour: 10.0,
            pace: 1.0,
        }
    }
}

impl Clock {
    /// Lets this many seconds go by.
    pub fn go_on(&mut self, seconds: f64) {
        self.pass(seconds * self.pace / 60.0);
    }

    /// Moves the clock on by some hours, as a night at an inn or a journey does.
    pub fn pass(&mut self, hours: f64) {
        let all = self.hour + hours.max(0.0);
        self.day += (all / 24.0) as u32;
        self.hour = all % 24.0;
    }

    /// The time, as `14:05`.
    pub fn time(&self) -> String {
        let minutes = (self.hour * 60.0) as u32;
        format!("{:02}:{:02}", minutes / 60, minutes % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_takes_24_minutes() {
        let mut c = Clock::default();
        c.go_on(24.0 * 60.0);
        assert_eq!((c.day, c.time().as_str()), (1, "10:00"));
    }

    #[test]
    fn a_journey_moves_it_on() {
        let mut c = Clock::default();
        c.pass(8.0 * 24.0 + 15.5);
        assert_eq!((c.day, c.time().as_str()), (9, "01:30"));
    }
}
