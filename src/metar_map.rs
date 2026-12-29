use crate::led::color_by_metar;
use crate::{config, metar};
use smart_leds::{RGB8, SmartLedsWrite};
use std::error::Error;
use std::sync::LazyLock;
use std::time::Instant;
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

/// Updates the map LEDs from the latest METAR flight categories when a refresh is due.
///
/// Returns immediately if `next_refresh` is still in the future. Otherwise, each
/// airport uses the first available flight category from its own report or its
/// fallbacks, in configuration order.
///
/// Uses fixed-delay scheduling, so missed refreshes are skipped. Once the LED
/// colors are ready, sets `next_refresh` to the current time plus
/// `METAR_REFRESH_INTERVAL` before writing to the strip.
///
/// If fetching METAR data fails, logs a warning, leaves the LEDs unchanged,
/// sets `next_refresh` to the current time plus `METAR_RETRY_INTERVAL`, and
/// returns `Ok(())`.
///
/// # Errors
///
/// Returns an error if writing to the LED strip fails. The normal refresh
/// deadline remains in effect.
pub fn refresh_map_leds(
    next_refresh: &mut Instant,
    led_stripe: &mut Ws2812Esp32Rmt,
) -> Result<(), Box<dyn Error>> {
    if Instant::now() < *next_refresh {
        return Ok(());
    }

    match get_current_flight_category_colors() {
        Ok(state) => {
            // Schedule first so an LED error doesn't trigger a new download every loop.
            *next_refresh = Instant::now() + config::METAR_REFRESH_INTERVAL;
            led_stripe.write(state)?;
        }
        Err(error) => {
            log::warn!(
                "METAR refresh failed: {error}; retrying in {} seconds",
                config::METAR_RETRY_INTERVAL.as_secs()
            );
            *next_refresh = Instant::now() + config::METAR_RETRY_INTERVAL;
        }
    }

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
