mod parameters;
mod calendar;

use crate::calendar::Calendar;
use crate::parameters::Parameters;

fn main() {
    let parameters = Parameters::new();
    let calendar = Calendar::new(parameters.start_date.unwrap(), parameters.month_count);
    calendar.print(parameters.width as usize);
    // calendar.months.iter().for_each(|month| {
    //     month.weeks.iter().for_each(|week| println!("{week}"));
    // });
}
