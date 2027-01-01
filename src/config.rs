// Configuration compiled into the firmware. Rebuild and flash after changes.

use std::time::Duration;

pub const PROVISIONING_WIFI_SSID: &str = "MetarMap-Setup";
pub const PROVISIONING_WIFI_PASSWORD: &str = "Hello-MetarMap-123";
pub const PROVISIONING_WIFI_TIMEOUT: Duration = Duration::from_mins(3);

// NVS namespace and key names are limited to 15 characters.
pub const NVS_NAMESPACE: &str = "metar_map_wifi";
pub const NVS_KEY_PRIMARY: &str = "wifi_cfg_a";
pub const NVS_KEY_BACKUP: &str = "wifi_cfg_b";

pub const LED_STRIP_BRIGHTNESS: u8 = 20;
pub const METAR_REFRESH_INTERVAL: Duration = Duration::from_mins(10);
pub const METAR_RETRY_INTERVAL: Duration = Duration::from_secs(60);
pub const METAR_REFRESH_MAX_RETRIES: u8 = 3;

pub const OTA_REFRESH_INTERVAL: Duration = Duration::from_hours(1);
pub const OTA_GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/oleksii-suprun/metar-map-esp32/releases/latest";

pub struct AirportConfig {
    pub icao_id: &'static str,
    pub led_index: usize,
    pub fallbacks: &'static [&'static str],
}

pub const AIRPORTS: &[AirportConfig] = &[
    AirportConfig {
        icao_id: "CYAZ",
        led_index: 0,
        fallbacks: &["CYQQ", "CYCD", "CYBL"],
    },
    AirportConfig {
        icao_id: "CBS8",
        led_index: 1,
        fallbacks: &["CYCD", "CYQQ", "CYAZ"],
    },
    AirportConfig {
        icao_id: "CAH3",
        led_index: 2,
        fallbacks: &["CYQQ", "CYCD", "CYBL"],
    },
    AirportConfig {
        icao_id: "CYQQ",
        led_index: 3,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "CYBL",
        led_index: 4,
        fallbacks: &["CYQQ", "CYPW"],
    },
    AirportConfig {
        icao_id: "CCI9",
        led_index: 5,
        fallbacks: &["CYBL", "CYPW", "CYQQ"],
    },
    AirportConfig {
        icao_id: "CYPW",
        led_index: 6,
        fallbacks: &["CYQQ", "CYBL", "CYCD"],
    },
    AirportConfig {
        icao_id: "CYGB",
        led_index: 7,
        fallbacks: &["CYPW", "CYQQ", "CYBL"],
    },
    AirportConfig {
        icao_id: "CAT4",
        led_index: 8,
        fallbacks: &["CYCD", "CYQQ", "CYYJ"],
    },
    AirportConfig {
        icao_id: "CAP3",
        led_index: 9,
        fallbacks: &["CYCD", "CYVR", "CYPW"],
    },
    AirportConfig {
        icao_id: "CYSE",
        led_index: 10,
        fallbacks: &["CYVR", "CYPK", "CYXX"],
    },
    AirportConfig {
        icao_id: "CYVR",
        led_index: 11,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "CZBB",
        led_index: 12,
        fallbacks: &["CYVR", "CYXX", "CYYJ"],
    },
    AirportConfig {
        icao_id: "CYPK",
        led_index: 13,
        fallbacks: &["CYXX", "CYVR", "CYHE"],
    },
    AirportConfig {
        icao_id: "CYNJ",
        led_index: 14,
        fallbacks: &["CYXX", "CYPK", "CYVR"],
    },
    AirportConfig {
        icao_id: "CYXX",
        led_index: 15,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "CYCW",
        led_index: 16,
        fallbacks: &["CYXX", "CYHE", "CYPK"],
    },
    AirportConfig {
        icao_id: "CYHE",
        led_index: 17,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "CYDC",
        led_index: 18,
        fallbacks: &["CYHE", "CYYF", "CYKA", "CYXX"],
    },
    AirportConfig {
        icao_id: "KW12",
        led_index: 19,
        fallbacks: &["KS52", "KOMK", "KEAT", "KEPH"],
    },
    AirportConfig {
        icao_id: "K6S9",
        led_index: 20,
        fallbacks: &["KS52", "KEAT", "KOMK", "KEPH"],
    },
    AirportConfig {
        icao_id: "K27W",
        led_index: 21,
        fallbacks: &["KEAT", "KS52", "KELN", "KEPH"],
    },
    AirportConfig {
        icao_id: "K1S2",
        led_index: 22,
        fallbacks: &["KAWO", "KPAE", "KBVS"],
    },
    AirportConfig {
        icao_id: "K3W5",
        led_index: 23,
        fallbacks: &["KBVS", "KAWO", "KBLI"],
    },
    AirportConfig {
        icao_id: "KAWO",
        led_index: 24,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "KPAE",
        led_index: 25,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "K13W",
        led_index: 26,
        fallbacks: &["KNUW", "KNRA", "KAWO", "KPAE"],
    },
    AirportConfig {
        icao_id: "KBVS",
        led_index: 27,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "KBLI",
        led_index: 28,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "K38W",
        led_index: 29,
        fallbacks: &["KBLI", "CYXX", "KBVS"],
    },
    AirportConfig {
        icao_id: "K1RL",
        led_index: 30,
        fallbacks: &["CYVR", "KBLI", "CYYJ"],
    },
    AirportConfig {
        icao_id: "CLH3",
        led_index: 31,
        fallbacks: &["CYYJ", "KFHR", "CYCD"],
    },
    AirportConfig {
        icao_id: "CML2",
        led_index: 32,
        fallbacks: &["CYYJ", "CYCD", "KFHR"],
    },
    AirportConfig {
        icao_id: "CYCD",
        led_index: 33,
        fallbacks: &["CYYJ", "CYQQ", "KFHR"],
    },
    AirportConfig {
        icao_id: "CAM3",
        led_index: 34,
        fallbacks: &["CYYJ", "CYCD", "KFHR"],
    },
    AirportConfig {
        icao_id: "CYYJ",
        led_index: 35,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "KORS",
        led_index: 36,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "KFHR",
        led_index: 37,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "KS31",
        led_index: 38,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "K74S",
        led_index: 39,
        fallbacks: &["KBVS", "KNUW", "KNRA"],
    },
    AirportConfig {
        icao_id: "KNUW",
        led_index: 40,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "KOKH",
        led_index: 41,
        fallbacks: &["KNUW", "KNRA", "KBVS"],
    },
    AirportConfig {
        icao_id: "KNRA",
        led_index: 42,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "K0S9",
        led_index: 43,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "KNOW",
        led_index: 44,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "CYWH",
        led_index: 45,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "KCLM",
        led_index: 46,
        fallbacks: &[],
    },
    AirportConfig {
        icao_id: "K11S",
        led_index: 47,
        fallbacks: &["KCLM", "KNOW", "KUIL"],
    },
    AirportConfig {
        icao_id: "KS18",
        led_index: 48,
        fallbacks: &["KUIL", "KCLM", "KNOW"],
    },
    AirportConfig {
        icao_id: "KUIL",
        led_index: 49,
        fallbacks: &[],
    },
];
