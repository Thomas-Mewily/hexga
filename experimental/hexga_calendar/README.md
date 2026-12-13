🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

# hexga_calendar

The [`Calendar`] singleton: the local date and time, and named periods to check them, so that the code
(or the data, like an animation) refers to `"xmas"` or `"night"` instead of hardcoding dates.

```rust
use hexga_calendar::prelude::*;
use hexga_core::prelude::*; // Insert

// The default periods can be checked by name...
let _ = Calendar.is_now("xmas");
// ...and changed, or new ones added.
Calendar.insert("lunch", "12:00..13:30".parse().unwrap());
Calendar.insert("winter_night", "winter & night".parse().unwrap());

// Any date can be checked.
let date: DateTime = "2026-12-25 22:00:00".parse().unwrap();
assert!(Calendar.contains("xmas & night", date));
assert!(!Calendar.contains("weekend", date)); // a Friday

// The date of the calendar can be frozen (to test, to travel in time...): `None` follows the clock again.
// Calendar.set_now(Some(date));
```

## Periods

A [`Period`] is written as text, the same in the code and in the files:

| Text | Period |
|---|---|
| `12-25` | a day, every year (month-day) |
| `12-20..01-05` | the days between, both included, every year (it can go over the new year) |
| `2026-12-25` | a day of a year |
| `2026-12-20..2027-01-05` | the days between, both included |
| `20:00..06:00`, `12:15:30..12:16` | the times of the day between, the end excluded (it can go over midnight) |
| `monday` ... `sunday` | a day of the week |
| `always` | always |
| `xmas` | the period of this name in the calendar |
| `a & b`, `a \| b`, `!a`, `(a)` | both, either, not, grouping |

The default named periods are `morning`, `afternoon`, `evening`, `night`, `day`, `weekend`, `new_year`, `valentine`,
`halloween` (October 31, until 06:00 the next day), `spooky` (from October 25 to the end of `halloween`), `xmas`, and the seasons `spring`, `summer`, `autumn`, `winter`
(of the northern hemisphere). They can be replaced, removed, or loaded from a file ([`Periods`] is [`Load`] and [`Save`]):

```ron
{
    "xmas": "12-20..12-26",
    "night": "21:00..06:00",
    "festival": "2027-07-14..2027-07-16",
}
```

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.