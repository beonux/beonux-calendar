//! On which day a week begins, by country. The list is what macOS 27 says for each one (Unicode's common data).

const SUNDAY: &str = "AG AS BD BR BS BT BW BZ CA CN CO DM DO ET GT GU HK HN ID IL IN IS JM JO JP KE KH KR LA MH MM MO \
    MT MX MZ NI NP PA PE PH PK PR PT PY SA SG SV TH TT TW UM US VE VI WS YE ZA ZW";
const SATURDAY: &str = "AF BH DJ EG IQ IR KW LY OM QA SD SY";

/// The first day of the week for a name such as `en_US.UTF-8`: 0 is Monday, as in most countries.
#[must_use]
pub fn first_weekday(locale: &str) -> u32 {
    let name = locale.split(['.', '@']).next().unwrap_or_default();
    let country = name.split(['_', '-']).nth(1).unwrap_or_default();
    let is_in = |list: &str| list.split(' ').any(|known| known == country);
    match country {
        "MV" => 4,
        _ if is_in(SATURDAY) => 5,
        _ if is_in(SUNDAY) => 6,
        _ => 0,
    }
}
