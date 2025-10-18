use chrono::{Datelike, NaiveDate, Weekday};

pub struct Month {
    pub weeks: Vec<String>,
}

type Months = Vec<Month>;

pub struct Calendar {
    pub months: Months,
}

impl Calendar {
    pub fn new(start_date: NaiveDate, month_count: u8) -> Self {
        let mut months: Months = vec![];
        for index in 0..month_count {
            let date = start_date
                .checked_add_months(chrono::Months::new(index as u32))
                .unwrap();
            let mut day = Calendar::first_day(date);
            let last_day = Calendar::last_day(date);
            let one_day = chrono::Days::new(1);
            let mut line = vec![];
            let mut lines = vec![Calendar::month_header(date)];
            lines.push(String::from("Su Mo Tu We Th Fr Sa"));
            while day <= last_day {
                if day.month() != date.month() {
                    line.push(String::from("  "));
                } else {
                    line.push(format!("{:>2}", day.day()));
                }
                if day.weekday() == Weekday::Sat {
                    lines.push(line.join(" "));
                    line.clear();
                }
                day = day.checked_add_days(one_day).unwrap();
            }
            months.push(Month { weeks: lines });
        }
        Self { months }
    }

    pub fn print(&self, width: usize) {
        // Print the months in width-sized chunks
        self.months.chunks(width).for_each(|month_chunk| {
            // Get the maximum number of lines in the chunk
            let lines = month_chunk.iter().fold(0, |lines, month| {
                if month.weeks.len() > lines {
                    month.weeks.len()
                } else {
                    lines
                }
            });
            // Print each line of each month
            (0..lines).for_each(|line| {
                month_chunk.iter().for_each(|month| {
                    if line < month.weeks.len() {
                        print!("{}", month.weeks[line]);
                    } else {
                        // If the month has too few lines, print spaces
                        print!("{}", " ".repeat(20));
                    }
                    print!("  ");
                });
                println!(); // End the line
            });
            println!(); // Space between rows
        });
    }
}
impl Calendar {
    /// Returns the first Sunday on the month calendar, even if it's the previous month
    fn first_day(date: NaiveDate) -> NaiveDate {
        date.checked_sub_days(chrono::Days::new(
            date.weekday().num_days_from_sunday() as u64
        ))
        .unwrap()
    }
    /// Returns the last Saturday on the month calendar, even if it's the following month
    fn last_day(date: NaiveDate) -> NaiveDate {
        let last_day_of_month = date
            .checked_add_months(chrono::Months::new(1))
            .unwrap()
            .checked_sub_days(chrono::Days::new(1))
            .unwrap();
        let last_weekday = last_day_of_month.weekday().num_days_from_sunday();
        last_day_of_month
            .checked_add_days(chrono::Days::new(6 - last_weekday as u64))
            .unwrap()
    }
    fn month_name<'a>(month_number: u32) -> &'a str {
        [
            "",
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ][month_number as usize]
    }
    /// Returns a string with the month name and year formatted to 20 characters
    fn month_header(date: NaiveDate) -> String {
        format!("{:^20}", format!("{} {}", Calendar::month_name(date.month()), date.year()))
    }
}
