use chrono::{Datelike, Local, Months, NaiveDate};
use clap::{Arg, ArgAction, command, value_parser};

#[derive(Debug)]
pub struct Parameters {
    pub start_date: Option<NaiveDate>,
    pub month_count: u8,
    pub width: u8,
}

impl Parameters {
    pub fn new() -> Self {
        let matches = command!() // requires `cargo` feature
            .arg(
                Arg::new("month")
                    .short('m')
                    .long("month")
                    .help("The month (1-12) to display. [default: current month]")
                    .value_parser(value_parser!(u32))
                    .conflicts_with("current_year")
            )
            .arg(
                Arg::new("year")
                    .short('y')
                    .long("year")
                    .help("The year to display. [default: current year]")
                    .value_parser(value_parser!(i32))
            )
            .arg(
                Arg::new("current_year")
                    .short('Y')
                    .help("Display a calendar for the full year.")
                    .action(ArgAction::SetTrue)
                    .conflicts_with_all(["month"])
            )
            .arg(
                Arg::new("three")
                    .short('3')
                    .help("Display prev/current/next months. Same as --extra 1")
                    .conflicts_with_all(["current_year", "extra", "before", "after"])
                    .action(ArgAction::SetTrue)
            )
            .arg(
                Arg::new("extra")
                    .short('x')
                    .long("extra")
                    .value_parser(value_parser!(u8))
                    .help("Sets number of months to display before and after.")
                    .conflicts_with_all(["current_year", "three", "before", "after"])
                    .required(false)
            )
            .arg(
                Arg::new("before")
                    .short('b')
                    .long("before")
                    .help("Display number of months before.")
                    .value_parser(value_parser!(u8))
                    .conflicts_with_all(["current_year", "extra"])
            )
            .arg(
                Arg::new("after")
                    .short('a')
                    .long("after")
                    .help("Display number of months after.")
                    .value_parser(value_parser!(u8))
                    .conflicts_with_all(["current_year", "extra"])
            )
            .arg(
                Arg::new("width")
                    .short('w')
                    .long("width")
                    .help("Display number of months per line.")
                    .value_parser(value_parser!(u8))
                    .default_value("3")
            )
            .get_matches();

        if matches.get_flag("current_year") {
            Self {
                start_date: NaiveDate::from_ymd_opt(
                    *matches.get_one("year").unwrap_or(&Local::now().year()),
                    1,
                    1,
                ),
                month_count: 12,
                width: *matches.get_one("width").unwrap_or(&3),
            }
        } else {
            let (before, after) = if matches.get_flag("three") {
                (1, 1)
            } else if matches.contains_id("extra") {
                let extra: u8 = *matches.get_one("extra").unwrap_or(&0);
                (extra, extra)
            } else {
                (
                    *matches.get_one("before").unwrap_or(&0),
                    *matches.get_one("after").unwrap_or(&0),
                )
            };

            let now = Local::now();
            let month = *matches.get_one("month").unwrap_or(&now.month());
            let year = *matches.get_one("year").unwrap_or(&now.year());
            let start_date = if let Some(date) = NaiveDate::from_ymd_opt(year, month, 1) {
                date.checked_sub_months(Months::new(before as u32))
            } else {
                None
            };

            Self {
                start_date,
                month_count: before + 1 + after,
                width: *matches.get_one("width").unwrap_or(&3),
            }
        }
    }
}
