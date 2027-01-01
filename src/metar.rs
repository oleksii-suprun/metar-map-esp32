use crate::http;
use serde::Deserialize;
use std::collections::HashMap;
use std::error::Error;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metar {
    icao_id: String,
    pub(crate) flt_cat: Option<FlightCategory>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum FlightCategory {
    Vfr,
    Mvfr,
    Ifr,
    Lifr,
}

#[derive(Debug, Deserialize)]
struct MetarError {
    error: String,
}

pub fn get_metar_data_by_airports(
    airport_codes: &[&str],
) -> Result<HashMap<String, Metar>, Box<dyn Error>> {
    let url = format!(
        "https://aviationweather.gov/api/data/metar?ids={}&format=json",
        airport_codes.join(",")
    );

    let response = http::get(&url, &[("Accept", "application/json")])?;

    match response.code {
        200 => {
            let metars: Vec<Metar> = serde_json::from_slice(&response.payload)?;

            Ok(metars
                .into_iter()
                .map(|metar| (metar.icao_id.clone(), metar))
                .collect())
        }
        _ => {
            let message = serde_json::from_slice::<MetarError>(&response.payload)
                .map(|error| error.error)
                .unwrap_or_else(|_| String::from_utf8_lossy(&response.payload).into_owned());

            Err(format!("METAR API returned HTTP {}: {message}", response.code).into())
        }
    }
}
