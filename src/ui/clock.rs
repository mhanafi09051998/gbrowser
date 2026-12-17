//! Local time, greeting and the OS "reduce animations" preference for the homepage.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LocalTime {
    pub weekday: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
}

const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub fn greeting(hour: u16) -> &'static str {
    match hour {
        0..=11 => "Good morning",
        12..=17 => "Good afternoon",
        _ => "Good evening",
    }
}

pub fn format_clock(t: &LocalTime) -> String {
    format!(
        "{}, {} {} \u{b7} {:02}:{:02}",
        DAYS[usize::from(t.weekday % 7)],
        MONTHS[usize::from(t.month.clamp(1, 12) - 1)],
        t.day,
        t.hour,
        t.minute
    )
}

#[cfg(windows)]
pub fn local_time() -> LocalTime {
    use windows::Win32::System::SystemInformation::GetLocalTime;
    let t = unsafe { GetLocalTime() };
    LocalTime {
        weekday: t.wDayOfWeek,
        month: t.wMonth,
        day: t.wDay,
        hour: t.wHour,
        minute: t.wMinute,
    }
}

#[cfg(not(windows))]
pub fn local_time() -> LocalTime {
    LocalTime { month: 1, day: 1, ..Default::default() }
}

/// True when Windows has "Show animations in Windows" switched off.
#[cfg(windows)]
pub fn prefers_reduced_motion() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };
    let mut on: i32 = 1;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&mut on as *mut i32).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    ok.is_ok() && on == 0
}

#[cfg(not(windows))]
pub fn prefers_reduced_motion() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_follows_hour() {
        assert_eq!(greeting(7), "Good morning");
        assert_eq!(greeting(12), "Good afternoon");
        assert_eq!(greeting(21), "Good evening");
    }

    #[test]
    fn clock_is_formatted() {
        let t = LocalTime { weekday: 3, month: 12, day: 17, hour: 9, minute: 5 };
        assert_eq!(format_clock(&t), "Wednesday, Dec 17 \u{b7} 09:05");
    }
}
