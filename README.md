# cal

Oct 2025

Another command line calendar printing program, this time in Rust.

License: [MIT](LICENSE)
```
Usage: cal [OPTIONS]

Options:
  -m, --month <month>    The month (1-12) to display. [default: current month]
  -y, --year <year>      The year to display. [default: current year]
  -Y                     Display a calendar for the full year.
  -3                     Display prev/current/next months. Same as --extra 1
  -x, --extra <extra>    Sets number of months to display before and after.
  -b, --before <before>  Display number of months before.
  -a, --after <after>    Display number of months after.
  -w, --width <width>    Display number of months per line. [default: 3]
  -h, --help             Print help
  -V, --version          Print version

```