use std::time::{SystemTime, UNIX_EPOCH};

fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap_year(year) { 29 } else { 28 },
        _ => 0,
    }
}

fn system_time_to_datetime(sys_time: SystemTime) -> Option<(i32, u32, u32, u32, u32, u32)> {
    sys_time.duration_since(UNIX_EPOCH).ok().map(|d| {
        let total_seconds = d.as_secs() as u32;
        let mut total_days = total_seconds / 60 / 60 / 24;
        
        // Calculate year
        let mut year = 1970;
        while total_days > (if is_leap_year(year) { 366 } else { 365 }) {
            year += 1;
            total_days -= if is_leap_year(year) { 366 } else { 365 };
        }
        
        // Calculate month and day
        let mut remaining_days = total_days;
        if is_leap_year(year) {
            remaining_days -= 365; // Already counted leap year day
        }
        
        let mut month = 1;
        while remaining_days >= days_in_month(year, month) {
            remaining_days -= days_in_month(year, month);
            month += 1;
        }
        
        let day = remaining_days + 1; // Days are 1-based
        
        // Calculate time components
        let hour = (total_seconds / 60 / 60 % 24) as u32;
        let minute = (total_seconds / 60 % 60) as u32;
        let second = (total_seconds % 60) as u32;
        
        (year, month, day, hour, minute, second)
    })
}

fn main() {
    let now = SystemTime::now();
    if let Some((year, month, day, hour, minute, second)) = system_time_to_datetime(now) {
        println!("Current datetime: {}-{:02}-{:02} {:02}:{:02}:{:02}", year, month, day, hour, minute, second);
    } else {
        println!("Failed to convert system time");
    }
}
