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

fn datetime_to_system_time(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> Option<SystemTime> {
    let mut total_days = 0;
    for y in 1970..year {
        total_days += if is_leap_year(y) { 366 } else { 365 };
    }
    for m in 1..month {
        total_days += days_in_month(year, m);
    }
    total_days += day - 1;

    let total_seconds = total_days as u64 * 24 * 60 * 60
        + hour as u64 * 60 * 60
        + minute as u64 * 60
        + second as u64;

    UNIX_EPOCH.checked_add(std::time::Duration::from_secs(total_seconds))
}

fn main() {
    let now = SystemTime::now();
    if let Some((year, month, day, hour, minute, second)) = system_time_to_datetime(now) {
        println!("Current datetime: {}-{:02}-{:02} {:02}:{:02}:{:02}", year, month, day, hour, minute, second);

        if let Some(converted_back) = datetime_to_system_time(year, month, day, hour, minute, second) {
            println!("SUCCESS: converted back to SystemTime: {:?}", converted_back);
        } else {
            println!("Failed to convert datetime back to system time");
        }
    } else {
        println!("Failed to convert system time");
    }
}
