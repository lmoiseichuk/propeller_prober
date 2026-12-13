//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Numbers as the screen prints them**: each reading to the precision it has, with its unit,
//! in the documents' own style -- thousands separated by commas ("13,000 RPM"), a space before a
//! unit and before a per cent sign ("18 %").
//!
//! **A reading the board does not have is [`NONE`]**, the protocol's own mark for no value, never
//! a zero: a zero would be a reading. So is a number that is not one -- `NaN` or infinite, as a
//! division by nothing gives -- which no sensor reports and no screen should show as digits.

/// What the screen shows for a value it does not have: the protocol's mark for no value.
pub const NONE: &str = "-";

/// **`value` rounded to a whole number, its thousands separated by commas**: 13002 is "13,002".
pub fn thousands(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    // Walk the digits left to right; a comma goes before each group of three counted from the
    // right, which is wherever the digits still to come are a multiple of three.
    let count = digits.len();
    for (index, digit) in digits.chars().enumerate() {
        let remaining = count - index;
        if index > 0 && remaining.is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// **A speed in RPM**, a whole number with its thousands separated: "13,002". Below zero, or not
/// a number, is [`NONE`].
pub fn rpm(value: Option<f32>) -> String {
    match value {
        Some(rpm) if rpm.is_finite() && rpm >= 0.0 => thousands(rpm.round() as u64),
        _ => NONE.to_owned(),
    }
}

/// **The supply's voltage from millivolts, to the hundredth of a volt**, without its unit:
/// 8986 mV is "8.99". The hundredths are rounded, half up, in whole numbers: 8995 mV is "9.00".
pub fn volts(millivolts: Option<u32>) -> String {
    match millivolts {
        Some(millivolts) => {
            // `saturating_add` stops at the largest `u32` rather than overflowing, which a debug
            // build would stop on: no INA226 reads that much, but the screen never panics.
            let hundredths = millivolts.saturating_add(5) / 10;
            format!("{}.{:02}", hundredths / 100, hundredths % 100)
        }
        None => NONE.to_owned(),
    }
}

/// **`value` to `decimals` places, then `unit` after a space** -- "23.9 g" -- or [`NONE`] and the
/// unit for no value, "- g", so the reader still sees what is missing.
///
/// A value that rounds to zero is printed as zero, never "-0.0": formatting keeps the sign of a
/// tiny negative number, and a thrust of "-0.0 g" would read as a reading below nothing.
pub fn with_unit(value: Option<f32>, decimals: usize, unit: &str) -> String {
    match value {
        Some(number) if number.is_finite() => {
            // `{number:.decimals$}` formats to `decimals` places, the `$` naming the variable
            // that holds the count.
            let text = format!("{number:.decimals$}");
            // `trim_start_matches('-')` drops the sign; if all that is left is zeros and a point,
            // the number rounded to zero and the sign goes.
            let unsigned = text.trim_start_matches('-');
            match only_zeros(unsigned) {
                true => format!("{unsigned} {unit}"),
                false => format!("{text} {unit}"),
            }
        }
        _ => format!("{NONE} {unit}"),
    }
}

/// Whether `digits` is nothing but zeros and a decimal point: a number that rounded to zero.
fn only_zeros(digits: &str) -> bool {
    for character in digits.chars() {
        if character != '0' && character != '.' {
            return false;
        }
    }
    true
}

/// **A mass in grams, to a tenth**: "2.4 g". The cell weighs a propeller to about a tenth or two
/// of a gram, so a second decimal would only be noise.
pub fn grams(value: Option<f32>) -> String {
    with_unit(value, 1, "g")
}

/// **Thrust in grams**: to a tenth below 100 g -- "23.9 g" -- and whole from there, "-110 g", where
/// a tenth is far below what a live reading holds still to.
pub fn thrust(value: Option<f32>) -> String {
    match value {
        Some(grams) if grams.is_finite() && grams.abs() >= 99.95 => with_unit(Some(grams), 0, "g"),
        _ => with_unit(value, 1, "g"),
    }
}

/// **Power in watts**: two decimals below 10 W -- "3.02 W" -- one above, "36.0 W".
pub fn watts(value: Option<f32>) -> String {
    match value {
        Some(watts) if watts.is_finite() && watts.abs() >= 9.995 => with_unit(Some(watts), 1, "W"),
        _ => with_unit(value, 2, "W"),
    }
}

/// **A current from milliamperes, in amperes to the hundredth**: 336 mA is "0.34 A".
pub fn amperes(milliamperes: Option<f32>) -> String {
    let amperes = match milliamperes {
        Some(milliamperes) => Some(milliamperes / 1000.0),
        None => None,
    };
    with_unit(amperes, 2, "A")
}

/// **A temperature in whole degrees Celsius**, as the ESC reports it: "27 °C".
pub fn celsius(value: Option<f32>) -> String {
    with_unit(value, 0, "°C")
}

/// **A duration, as a clock shows one**: "0:42", "10:51", and with hours "1:02:03".
pub fn duration(seconds: Option<u32>) -> String {
    let Some(seconds) = seconds else {
        return NONE.to_owned();
    };
    let hours = seconds / 3600;
    let minutes = seconds / 60 % 60;
    let rest = seconds % 60;
    match hours {
        0 => format!("{minutes}:{rest:02}"),
        _ => format!("{hours}:{minutes:02}:{rest:02}"),
    }
}

/// **The card's free space**: in gigabytes to a tenth from 1,000 MB -- "58.3 GB" -- else in
/// megabytes, "850 MB". A gigabyte is 1,000 megabytes, as the card's "64 GB" counts them.
pub fn card_space(megabytes: u32) -> String {
    match megabytes {
        0..=999 => format!("{megabytes} MB"),
        _ => format!("{:.1} GB", megabytes as f64 / 1000.0),
    }
}

/// **A share in per cent, whole**: "18 %". Not a number is [`NONE`].
pub fn percent(value: Option<f32>) -> String {
    match value {
        Some(share) if share.is_finite() => {
            // `+ 0.0` turns a negative zero, which rounding a small negative share gives, into a
            // plain one.
            let whole = share.round() + 0.0;
            format!("{whole:.0} %")
        }
        _ => format!("{NONE} %"),
    }
}

/// **A count of things**: "no clients", "1 client", "4 clients".
pub fn count(number: u32, one: &str, many: &str) -> String {
    match number {
        0 => format!("no {many}"),
        1 => format!("1 {one}"),
        _ => format!("{number} {many}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_are_separated_by_commas() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1000), "1,000");
        assert_eq!(thousands(13002), "13,002");
        assert_eq!(thousands(99999), "99,999");
        assert_eq!(thousands(1234567), "1,234,567");
        assert_eq!(rpm(Some(13001.6)), "13,002");
        assert_eq!(rpm(None), "-");
        assert_eq!(rpm(Some(f32::NAN)), "-");
        assert_eq!(rpm(Some(-5.0)), "-");
    }

    #[test]
    fn volts_round_half_up_to_the_hundredth() {
        assert_eq!(volts(Some(8986)), "8.99");
        assert_eq!(volts(Some(8995)), "9.00");
        assert_eq!(volts(Some(8994)), "8.99");
        assert_eq!(volts(Some(20050)), "20.05");
        assert_eq!(volts(Some(0)), "0.00");
        assert_eq!(volts(None), "-");
        assert_eq!(volts(Some(u32::MAX)), "4294967.29");
    }

    #[test]
    fn a_unit_follows_a_space_and_no_value_keeps_its_unit() {
        assert_eq!(grams(Some(2.44)), "2.4 g");
        assert_eq!(grams(Some(-0.3)), "-0.3 g");
        assert_eq!(grams(Some(-0.04)), "0.0 g", "no negative zero");
        assert_eq!(grams(None), "- g");
        assert_eq!(thrust(Some(23.94)), "23.9 g");
        assert_eq!(thrust(Some(99.96)), "100 g");
        assert_eq!(thrust(Some(-110.4)), "-110 g");
        assert_eq!(watts(Some(3.019)), "3.02 W");
        assert_eq!(watts(Some(36.04)), "36.0 W");
        assert_eq!(watts(Some(9.996)), "10.0 W");
        assert_eq!(amperes(Some(336.0)), "0.34 A");
        assert_eq!(celsius(Some(27.4)), "27 °C");
        assert_eq!(celsius(Some(f32::INFINITY)), "- °C");
        assert_eq!(percent(Some(18.4)), "18 %");
        assert_eq!(percent(Some(-0.2)), "0 %");
    }

    #[test]
    fn durations_read_as_a_clock() {
        assert_eq!(duration(Some(42)), "0:42");
        assert_eq!(duration(Some(651)), "10:51");
        assert_eq!(duration(Some(3723)), "1:02:03");
        assert_eq!(duration(None), "-");
    }

    #[test]
    fn the_cards_space_in_its_largest_whole_unit() {
        assert_eq!(card_space(58_312), "58.3 GB");
        assert_eq!(card_space(999), "999 MB");
        assert_eq!(card_space(1000), "1.0 GB");
        assert_eq!(count(0, "client", "clients"), "no clients");
        assert_eq!(count(1, "client", "clients"), "1 client");
        assert_eq!(count(4, "client", "clients"), "4 clients");
    }
}
