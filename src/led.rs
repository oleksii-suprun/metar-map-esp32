use crate::config::LED_STRIP_BRIGHTNESS;
use crate::metar::{FlightCategory, Metar};
use smart_leds::RGB8;

const VFR: RGB8 = RGB8::new(0, LED_STRIP_BRIGHTNESS, 0);
const MVFR: RGB8 = RGB8::new(0, 0, LED_STRIP_BRIGHTNESS);
const IFR: RGB8 = RGB8::new(LED_STRIP_BRIGHTNESS, 0, 0);
const LIFR: RGB8 = RGB8::new(LED_STRIP_BRIGHTNESS, 0, LED_STRIP_BRIGHTNESS / 3);

const UNKNOWN: RGB8 = RGB8::new(
    LED_STRIP_BRIGHTNESS / 3,
    LED_STRIP_BRIGHTNESS / 3,
    LED_STRIP_BRIGHTNESS / 3,
);

pub fn color_by_metar(metar: &Option<&Metar>) -> RGB8 {
    metar
        .and_then(|report| report.flt_cat.as_ref())
        .map(color_by_flight_category)
        .unwrap_or(UNKNOWN)
}

pub fn color_by_flight_category(category: &FlightCategory) -> RGB8 {
    match category {
        FlightCategory::Vfr => VFR,
        FlightCategory::Mvfr => MVFR,
        FlightCategory::Ifr => IFR,
        FlightCategory::Lifr => LIFR,
    }
}
