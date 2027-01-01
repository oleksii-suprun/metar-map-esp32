use crate::led::color_by_metar;
use crate::{config, metar};
use smart_leds::{RGB8, SmartLedsWrite};
use std::error::Error;
use std::sync::LazyLock;
use ws2812_esp32_rmt_driver::Ws2812Esp32Rmt;

static ALL_KNOWN_AIRPORT_CODES: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    let mut codes = Vec::new();

    for airport in config::AIRPORTS {
        codes.push(airport.icao_id);
        codes.extend_from_slice(airport.fallbacks);
    }

    codes.sort_unstable();
    codes.dedup();
    codes
});

/// Fetches the latest METAR reports and updates the map LEDs.
///
/// Each airport uses its own flight category if available, then tries its
/// fallbacks in configuration order. If none provides a category, the LED
/// displays the unknown color.
///
/// # Errors
///
/// Returns an error if fetching or parsing the reports fails, leaving the LEDs
/// unchanged. Also returns an error if writing to the LED strip fails.
pub fn refresh_map_leds(led_stripe: &mut Ws2812Esp32Rmt) -> Result<(), Box<dyn Error>> {
    let colors = get_current_flight_category_colors()?;
    led_stripe.write(colors)?;
    Ok(())
}

fn get_current_flight_category_colors() -> Result<[RGB8; config::AIRPORTS.len()], Box<dyn Error>> {
    let mut flight_category_colors = [RGB8::default(); config::AIRPORTS.len()];
    let flt_categories = metar::get_metar_data_by_airports(&ALL_KNOWN_AIRPORT_CODES)?;

    for airport in config::AIRPORTS {
        let category = std::iter::once(airport.icao_id)
            .chain(airport.fallbacks.iter().copied())
            .find_map(|code| {
                flt_categories
                    .get(code)
                    .filter(|report| report.flt_cat.is_some())
            });

        let flight_category_color = color_by_metar(&category);

        log::debug!(
            "Setting LED {} ({}) to color {:?}",
            airport.led_index,
            airport.icao_id,
            flight_category_color
        );

        flight_category_colors[airport.led_index] = flight_category_color;
    }

    Ok(flight_category_colors)
}
