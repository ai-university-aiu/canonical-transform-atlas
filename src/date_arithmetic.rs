// Define a function called date_arithmetic_is_leap_year taking a year - Purpose: Decide whether February has twenty-nine days
fn date_arithmetic_is_leap_year(year: i64) -> bool {
    // Return the leap year rule result to the calling function - Purpose: Apply the Gregorian rule of four, one hundred, and four hundred
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

// Define a function called date_arithmetic_days_in_month taking a year and a month - Purpose: Know how many days a month holds
fn date_arithmetic_days_in_month(year: i64, month: i64) -> i64 {
    // Conditional block: Choose the length that matches the month - Purpose: Give each month its own length
    match month {
        // Match the thirty-day months - Purpose: Return thirty
        4 | 6 | 9 | 11 => 30,
        // Match February - Purpose: Return twenty-nine in leap years and twenty-eight otherwise
        2 => if date_arithmetic_is_leap_year(year) { 29 } else { 28 },
        // Match every other month - Purpose: Return thirty-one
        _ => 31,
    }
}

// Define a function called date_arithmetic_parse taking a text - Purpose: Turn a year-month-day text into a count of days since 1970-01-01, or nothing when invalid
pub fn date_arithmetic_parse(text: &str) -> Option<i64> {
    // Split the text at hyphens into parts - Purpose: Separate the year, month, and day
    let parts: Vec<&str> = text.split('-').collect();
    // Conditional block: If the shape is not four, two, and two digits, then perform the following actions - Purpose: Reject texts that are not strict dates
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 || !text.chars().all(|letter| letter.is_ascii_digit() || letter == '-') {
        // Return nothing to the calling function - Purpose: Signal an invalid date
        return None;
    }
    // Convert the three parts to numbers - Purpose: Prepare for range checks
    let (year, month, day): (i64, i64, i64) = (parts[0].parse().ok()?, parts[1].parse().ok()?, parts[2].parse().ok()?);
    // Conditional block: If the month or day is out of range, then perform the following actions - Purpose: Reject dates that do not exist
    if !(1..=12).contains(&month) || day < 1 || day > date_arithmetic_days_in_month(year, month) {
        // Return nothing to the calling function - Purpose: Signal an invalid date
        return None;
    }
    // Return the day count to the calling function - Purpose: Give a number that can be compared and subtracted
    Some(date_arithmetic_days_from_civil(year, month, day))
}

// Define a function called date_arithmetic_days_from_civil taking a year, month, and day - Purpose: Count days since 1970-01-01 with whole-number arithmetic only
pub fn date_arithmetic_days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    // Create a number variable called shifted_year with the year moved so the year starts in March - Purpose: Put the leap day at the end of the counting year
    let shifted_year = if month <= 2 { year - 1 } else { year };
    // Create a number variable called era with the four-hundred-year cycle number - Purpose: Split the calendar into repeating cycles
    let era = if shifted_year >= 0 { shifted_year } else { shifted_year - 399 } / 400;
    // Create a number variable called year_of_era with the year inside its cycle - Purpose: Count years within one cycle
    let year_of_era = shifted_year - era * 400;
    // Create a number variable called day_of_year with the day number counted from March first - Purpose: Count days within the shifted year
    let day_of_year = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    // Create a number variable called day_of_era with the day inside its cycle - Purpose: Count days within one cycle
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    // Return the day count to the calling function - Purpose: Shift the origin from year zero to 1970-01-01
    era * 146097 + day_of_era - 719468
}

// Define a function called date_arithmetic_format taking a day count - Purpose: Turn a count of days since 1970-01-01 back into a year-month-day text
pub fn date_arithmetic_format(days: i64) -> String {
    // Create a number variable called shifted with the days moved to the March-based origin - Purpose: Undo the shift used when counting
    let shifted = days + 719468;
    // Create a number variable called era with the four-hundred-year cycle number - Purpose: Split the calendar into repeating cycles
    let era = if shifted >= 0 { shifted } else { shifted - 146096 } / 146097;
    // Create a number variable called day_of_era with the day inside its cycle - Purpose: Count days within one cycle
    let day_of_era = shifted - era * 146097;
    // Create a number variable called year_of_era with the year inside its cycle - Purpose: Recover the year from the day count
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146096) / 365;
    // Create a number variable called day_of_year with the day inside the shifted year - Purpose: Recover the month and day
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // Create a number variable called month_index with the month counted from March - Purpose: Convert the day of year into a month
    let month_index = (5 * day_of_year + 2) / 153;
    // Create a number variable called day with the day of the month - Purpose: Finish the date
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    // Create a number variable called month with the calendar month - Purpose: Shift the March-based month back to January-based
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    // Create a number variable called year with the calendar year - Purpose: Add one to the year when the month is January or February
    let year = year_of_era + era * 400 + if month <= 2 { 1 } else { 0 };
    // Return the formatted text to the calling function - Purpose: Give a readable, sortable date
    format!("{:04}-{:02}-{:02}", year, month, day)
}
