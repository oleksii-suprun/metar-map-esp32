mod config;
mod device_status;
mod http;
mod led;
mod metar;
mod metar_map;
mod ota;
mod portal;

use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::rmt::config::{MemoryAccess, TxChannelConfig};
use esp_idf_svc::hal::units::Hertz;
use esp_idf_svc::sys;
use std::error::Error;
use std::ffi::{CStr, CString, NulError};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::device_status::{DeviceStatus, StatusIndicator};
use esp_idf_svc::hal::gpio::{Input, OutputPin, PinDriver, Pull};
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use smart_leds::{RGB8, SmartLedsWrite};
use std::ffi::c_void;
use std::thread::sleep;
use std::time::{Duration, Instant};
use ws2812_esp32_rmt_driver::{Ws2812Esp32Rmt, Ws2812Esp32RmtDriver, Ws2812Esp32RmtDriverError};

// Flags shared by the Wi-Fi callback and main loop.
static WIFI_READY: AtomicBool = AtomicBool::new(false);
static CREDENTIALS_SAVED: AtomicBool = AtomicBool::new(false);
static PROVISIONING_STARTED: AtomicBool = AtomicBool::new(false);
static PROVISIONING_STOPPED: AtomicBool = AtomicBool::new(false);

// Setup page bundled by build.rs and embedded in flash; the HTTP agent serves it by pointer.
static PORTAL_HTML: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/portal.html"));

// Use the generated C bindings so event IDs stay aligned with the component.
const ESP_WIFI_SERVICE_EVENT_DISCONNECTED: u16 =
    sys::esp_wifi_service_event_t_ESP_WIFI_SERVICE_EVENT_DISCONNECTED as u16;

const ESP_WIFI_SERVICE_EVENT_PROV_CREDENTIAL_RECEIVED: u16 =
    sys::esp_wifi_service_event_t_ESP_WIFI_SERVICE_EVENT_PROV_CREDENTIAL_RECEIVED as u16;

const ESP_WIFI_SERVICE_EVENT_STA_GOT_IP: u16 =
    sys::esp_wifi_service_event_t_ESP_WIFI_SERVICE_EVENT_STA_GOT_IP as u16;

const ESP_WIFI_SERVICE_EVENT_STA_LOST_IP: u16 =
    sys::esp_wifi_service_event_t_ESP_WIFI_SERVICE_EVENT_STA_LOST_IP as u16;

const ESP_WIFI_SERVICE_EVENT_PROV_STOPPED: u16 =
    sys::esp_wifi_service_event_t_ESP_WIFI_SERVICE_EVENT_PROV_STOPPED as u16;

const ESP_WIFI_SERVICE_EVENT_PROV_STARTED: u16 =
    sys::esp_wifi_service_event_t_ESP_WIFI_SERVICE_EVENT_PROV_STARTED as u16;

// Called by ESP-IDF when a Wi-Fi service event is published.
unsafe extern "C" fn wifi_event_handler(event: *const sys::adf_event_t, _ctx: *mut c_void) {
    let Some(event) = (unsafe { event.as_ref() }) else {
        return;
    };

    match event.event_id {
        ESP_WIFI_SERVICE_EVENT_STA_GOT_IP => {
            WIFI_READY.store(true, Ordering::Relaxed);
        }

        ESP_WIFI_SERVICE_EVENT_STA_LOST_IP | ESP_WIFI_SERVICE_EVENT_DISCONNECTED => {
            WIFI_READY.store(false, Ordering::Relaxed);
        }

        ESP_WIFI_SERVICE_EVENT_PROV_CREDENTIAL_RECEIVED => {
            CREDENTIALS_SAVED.store(true, Ordering::Relaxed);
        }

        ESP_WIFI_SERVICE_EVENT_PROV_STARTED => {
            PROVISIONING_STARTED.store(true, Ordering::Relaxed);
        }

        ESP_WIFI_SERVICE_EVENT_PROV_STOPPED => {
            PROVISIONING_STOPPED.store(true, Ordering::Relaxed);
        }

        _ => {}
    }
}

// Only for essential startup steps: continuing would use missing or partially
// initialized services. Restart without dropping configuration borrowed by C.
// Runtime errors stay in the main loop and keep that configuration alive.
fn or_restart<T>(operation: &str, result: Result<T, sys::EspError>) -> T {
    result.unwrap_or_else(|error| {
        log::error!("{operation} failed: {error}; restarting in 5 seconds");
        sleep(Duration::from_secs(5));
        unsafe { sys::esp_restart() }
    })
}

fn has_saved_profiles(
    profiles: sys::esp_wifi_service_profile_mgr_t,
) -> Result<bool, sys::EspError> {
    let mut count = 0;
    sys::esp!(unsafe { sys::esp_wifi_service_profile_mgr_count(profiles, &mut count) })?;
    Ok(count > 0)
}

fn resume_saved_wifi(wifi: *mut sys::esp_wifi_service_t) {
    if let Err(error) = sys::esp!(unsafe { sys::esp_wifi_service_request_reeval(wifi) })
        && error.code() != sys::ESP_ERR_NOT_FOUND
    {
        log::warn!("Could not resume saved Wi-Fi: {error}; hold BOOT to reopen setup");
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    setup();

    let _nvs_partition = EspDefaultNvsPartition::take_with(false)?;

    let peripherals = Peripherals::take()?;

    let wifi_profile_storage = configure_wifi_profile_storage()?;
    let wifi_profiles = configure_wifi_profiles(wifi_profile_storage)?;
    let wifi_agent = configure_wifi_provisioning_agent(wifi_profiles)?;
    let wifi = configure_wifi_service(wifi_profiles, wifi_agent)?;

    subscribe_and_start_wifi_service(wifi, wifi_event_handler);

    let mut external_led_stripe = create_led_driver(peripherals.pins.gpio10)?;
    let mut builtin_led = create_led_driver(peripherals.pins.gpio8)?;

    let boot_button = PinDriver::input(peripherals.pins.gpio9, Pull::Up)?;

    let mut next_metar_refresh = Instant::now();
    let mut metar_refresh_retries = 0;

    let mut next_firmware_update = Instant::now();

    let mut pressed_since: Option<Instant> = None;
    let mut press_handled = false;
    let mut provisioning_deadline: Option<Instant> = None;

    log::info!("Wi-Fi service started");
    log::info!(
        "With no saved profiles, join {} (password: {})",
        config::PROVISIONING_WIFI_SSID,
        config::PROVISIONING_WIFI_PASSWORD
    );
    log::info!("Open http://192.168.4.1/ to configure Wi-Fi; hold BOOT for 5s to reopen setup");

    init_leds(&mut external_led_stripe, &mut builtin_led)?;

    let mut status_indicator = StatusIndicator::new(builtin_led)?;

    ota::confirm_firmware()?;

    loop {
        handle_provisioning(
            wifi,
            wifi_profiles,
            &mut provisioning_deadline,
            &status_indicator,
        );

        poll_boot_button(&boot_button, wifi, &mut pressed_since, &mut press_handled);

        match current_device_status(wifi, wifi_profiles) {
            Ok(status) => status_indicator.set_status(status),
            Err(error) => {
                log::warn!("Cannot determine device status: {error}");
            }
        }

        // Runtime errors are logged, not returned: leaving main would stop the map
        // while the Wi-Fi service keeps running.
        if WIFI_READY.load(Ordering::Relaxed) {
            if Instant::now() >= next_metar_refresh {
                next_metar_refresh = Instant::now() + config::METAR_REFRESH_INTERVAL;

                match metar_map::refresh_map_leds(&mut external_led_stripe) {
                    Ok(_) => {
                        log::info!("METAR map updated successfully");
                        metar_refresh_retries = 0;
                    }
                    Err(error) if metar_refresh_retries < config::METAR_REFRESH_MAX_RETRIES => {
                        metar_refresh_retries += 1;
                        next_metar_refresh = Instant::now() + config::METAR_RETRY_INTERVAL;

                        log::warn!(
                            "METAR refresh failed: {error}; retrying in {} seconds (attempt {})",
                            config::METAR_RETRY_INTERVAL.as_secs(),
                            metar_refresh_retries,
                        );
                    }
                    Err(error) => {
                        metar_refresh_retries = 0;

                        let now = Instant::now();
                        let remaining = next_metar_refresh.saturating_duration_since(now);

                        log::warn!("METAR refresh failed: {error}. Retrying in {remaining:.0?}");
                    }
                }
            }

            if Instant::now() >= next_firmware_update {
                next_firmware_update = Instant::now() + config::OTA_REFRESH_INTERVAL;

                if let Err(error) = ota::update_firmware() {
                    log::warn!("Could not update the firmware: {error}");
                }
            }
        }

        sleep(Duration::from_millis(100));
    }
}

/// Converts a config string into a C string that is never freed.
/// ESP-IDF keeps the raw pointers we hand it, so they must stay valid for the whole program.
fn static_cstr(s: &str) -> Result<&'static CStr, NulError> {
    Ok(Box::leak(CString::new(s)?.into_boxed_c_str()))
}

fn current_device_status(
    wifi: *mut sys::esp_wifi_service_t,
    profiles: sys::esp_wifi_service_profile_mgr_t,
) -> Result<DeviceStatus, sys::EspError> {
    let mut provisioning = false;

    sys::esp!(unsafe { sys::esp_wifi_service_is_provisioning_running(wifi, &mut provisioning) })?;

    if provisioning {
        Ok(DeviceStatus::WifiProvisioning)
    } else if WIFI_READY.load(Ordering::Relaxed) {
        Ok(DeviceStatus::Ok)
    } else if has_saved_profiles(profiles)? {
        Ok(DeviceStatus::WifiDisconnected)
    } else {
        Ok(DeviceStatus::None)
    }
}

fn configure_wifi_profile_storage() -> Result<sys::esp_config_storage_t, Box<dyn Error>> {
    // esp_config_storage_init_nvs keeps the pointer to this struct (and its strings)
    // as its context instead of copying, so it all must live for the whole program.
    let storage_config: &'static sys::esp_config_storage_nvs_t =
        Box::leak(Box::new(sys::esp_config_storage_nvs_t {
            nvs_namespace: static_cstr(config::NVS_NAMESPACE)?.as_ptr(),
            key_primary: static_cstr(config::NVS_KEY_PRIMARY)?.as_ptr(),
            key_backup: static_cstr(config::NVS_KEY_BACKUP)?.as_ptr(),
        }));

    Ok(or_restart("Initialize storage", {
        let mut storage = null_mut();
        sys::esp!(unsafe { sys::esp_config_storage_init_nvs(storage_config, &mut storage) })
            .map(|()| storage)
    }))
}

fn configure_wifi_profiles(
    storage: sys::esp_config_storage_t,
) -> Result<sys::esp_wifi_service_profile_mgr_t, Box<dyn Error>> {
    let profile_config = sys::esp_wifi_service_profile_mgr_cfg_t {
        max_profiles: 3,
        storage,
        crypto: null(),
        crypto_extra_size: 0,
    };

    Ok(or_restart("Initialize profiles", {
        let mut profiles = null_mut();
        sys::esp!(unsafe { sys::esp_wifi_service_profile_mgr_init(&profile_config, &mut profiles) })
            .map(|()| profiles)
    }))
}

fn configure_wifi_provisioning_agent(
    profiles: sys::esp_wifi_service_profile_mgr_t,
) -> Result<sys::esp_wifi_service_prov_t, Box<dyn Error>> {
    let mut http = sys::esp_wifi_service_prov_http_config_t {
        name: c"http".as_ptr(),
        port: 80,
        profile_manager: profiles,
        register_cb: Some(portal::register_routes),
        register_ctx: profiles,
        default_priority: 10,
        ..Default::default()
    };

    http.softap.ssid = static_cstr(config::PROVISIONING_WIFI_SSID)?.as_ptr();
    http.softap.password = static_cstr(config::PROVISIONING_WIFI_PASSWORD)?.as_ptr();

    http.web_ui.data = PORTAL_HTML.as_ptr();
    http.web_ui.data_len = PORTAL_HTML.len() as _;
    http.web_ui.path = c"/".as_ptr();
    http.web_ui.content_type = c"text/html; charset=utf-8".as_ptr();

    Ok(or_restart("Create HTTP agent", {
        let mut agent: sys::esp_wifi_service_prov_t = null_mut();
        sys::esp!(unsafe { sys::esp_wifi_service_prov_http_create(&http, &mut agent,) })
            .map(|_| agent)
    }))
}

fn configure_wifi_service(
    profiles: sys::esp_wifi_service_profile_mgr_t,
    mut agent: sys::esp_wifi_service_prov_t,
) -> Result<*mut sys::esp_wifi_service_t, Box<dyn Error>> {
    let wifi_config = sys::esp_wifi_service_config_t {
        name: c"wifi_service".as_ptr(),
        profile_manager: profiles,
        prov_list: &mut agent,
        prov_num: 1,
        selector_policy: null(),
    };

    Ok(or_restart("Create Wi-Fi service", {
        let mut wifi: *mut sys::esp_wifi_service_t = null_mut();
        sys::esp!(unsafe { sys::esp_wifi_service_create(&wifi_config, &mut wifi,) }).map(|_| wifi)
    }))
}

fn subscribe_and_start_wifi_service(
    wifi: *mut sys::esp_wifi_service_t,
    wifi_event_handler: unsafe extern "C" fn(event: *const sys::adf_event_t, _ctx: *mut c_void),
) {
    let service = wifi.cast::<sys::esp_service_t>();

    let subscription = sys::adf_event_subscribe_info_t {
        event_id: u16::MAX, // ADF_EVENT_ANY_ID
        handler: Some(wifi_event_handler),
        ..Default::default()
    };

    or_restart(
        "Subscribe to Wi-Fi events",
        sys::esp!(unsafe { sys::esp_service_event_subscribe(service, &subscription,) }),
    );

    // Saved profiles -> start connecting.
    // No profiles    -> start the provisioning portal.
    or_restart(
        "Start Wi-Fi service",
        sys::esp!(unsafe { sys::esp_service_start(service) }),
    );
}

fn handle_provisioning(
    wifi: *mut sys::esp_wifi_service_t,
    profiles: sys::esp_wifi_service_profile_mgr_t,
    provisioning_deadline: &mut Option<Instant>,
    status_indicator: &StatusIndicator,
) {
    handle_provisioning_notifications(wifi, profiles, provisioning_deadline, status_indicator);
    check_provisioning_timeout(wifi, profiles, provisioning_deadline);
    handle_provisioning_stopped(wifi, provisioning_deadline);
}

fn handle_provisioning_notifications(
    wifi: *mut sys::esp_wifi_service_t,
    profiles: sys::esp_wifi_service_profile_mgr_t,
    provisioning_deadline: &mut Option<Instant>,
    status_indicator: &StatusIndicator,
) {
    if PROVISIONING_STARTED.swap(false, Ordering::Relaxed) {
        *provisioning_deadline = None;
        match has_saved_profiles(profiles) {
            Ok(true) => {
                *provisioning_deadline = Some(Instant::now() + config::PROVISIONING_WIFI_TIMEOUT);
                log::info!(
                    "Provisioning will time out after {} seconds",
                    config::PROVISIONING_WIFI_TIMEOUT.as_secs()
                );
            }
            Ok(false) => log::info!("No saved profiles; provisioning has no timeout"),
            Err(error) => {
                log::warn!("Cannot count saved profiles: {error}; keeping provisioning open");
            }
        }
    }

    if CREDENTIALS_SAVED.swap(false, Ordering::Relaxed) {
        status_indicator.show_once(DeviceStatus::WifiCredentialsSaved);

        *provisioning_deadline = None;
        log::info!("Wi-Fi credentials saved");
        // Give the HTTP response time to reach the browser before closing it.
        sleep(Duration::from_millis(500));
        if let Err(error) = sys::esp!(unsafe { sys::esp_wifi_service_stop_provisioning(wifi) }) {
            log::warn!("Could not stop provisioning: {error}; use the portal to retry");
        }
    }
}

fn check_provisioning_timeout(
    wifi: *mut sys::esp_wifi_service_t,
    profiles: sys::esp_wifi_service_profile_mgr_t,
    provisioning_deadline: &mut Option<Instant>,
) {
    if provisioning_deadline.is_some_and(|deadline| Instant::now() >= deadline) {
        *provisioning_deadline = None;
        // The last saved profile may have been removed during this session.
        match has_saved_profiles(profiles) {
            Ok(true) => {
                log::info!("Provisioning timed out; returning to saved Wi-Fi");
                if let Err(error) =
                    sys::esp!(unsafe { sys::esp_wifi_service_stop_provisioning(wifi) })
                {
                    log::warn!("Could not stop provisioning: {error}; use the portal to retry");
                }
            }
            Ok(false) => log::info!("No saved profiles; keeping provisioning open"),
            Err(error) => {
                log::warn!("Cannot count saved profiles: {error}; keeping provisioning open");
            }
        }
    }
}

fn handle_provisioning_stopped(
    wifi: *mut sys::esp_wifi_service_t,
    provisioning_deadline: &mut Option<Instant>,
) {
    if PROVISIONING_STOPPED.swap(false, Ordering::Relaxed) {
        *provisioning_deadline = None;
        // The browser stops the HTTP agent; main resumes the native selector.
        resume_saved_wifi(wifi);
    }
}

fn poll_boot_button(
    boot_button: &PinDriver<'_, Input>,
    wifi: *mut sys::esp_wifi_service_t,
    pressed_since: &mut Option<Instant>,
    press_handled: &mut bool,
) {
    // Hold BOOT for five seconds to re-enter provisioning.
    if boot_button.is_low() {
        let start = pressed_since.get_or_insert_with(Instant::now);

        if !*press_handled && start.elapsed() >= Duration::from_secs(5) {
            *press_handled = true;

            let mut running = false;
            match sys::esp!(unsafe {
                sys::esp_wifi_service_is_provisioning_running(wifi, &mut running)
            }) {
                Ok(()) if !running => {
                    log::info!("Starting Wi-Fi provisioning");
                    if let Err(error) =
                        sys::esp!(unsafe { sys::esp_wifi_service_start_provisioning(wifi) })
                    {
                        log::warn!(
                            "Could not start provisioning: {error}; release and hold BOOT to retry"
                        );
                        // Starting setup disconnects Wi-Fi before opening the
                        // portal. Try to restore saved Wi-Fi if opening fails.
                        resume_saved_wifi(wifi);
                    }
                }
                Ok(()) => {}
                Err(error) => {
                    log::warn!(
                        "Cannot read provisioning state: {error}; release and hold BOOT to retry"
                    );
                }
            }
        }
    } else {
        *pressed_since = None;
        *press_handled = false;
    }
}

fn create_led_driver<'d>(
    pin: impl OutputPin + 'd,
) -> Result<Ws2812Esp32Rmt<'d>, Ws2812Esp32RmtDriverError> {
    // Each ESP32-C6 TX channel has 48 symbols. The 64-symbol default consumes
    // both TX blocks, leaving no channel for the second LED output.
    let rmt_config = TxChannelConfig {
        resolution: Hertz(10_000_000),
        memory_access: MemoryAccess::Indirect {
            memory_block_symbols: 48,
        },
        ..Default::default()
    };

    let driver = Ws2812Esp32RmtDriver::new_with_config(pin, &rmt_config)?;
    Ws2812Esp32Rmt::new_with_ws2812_driver(driver)
}

fn setup() {
    // It is necessary to call this function once. Otherwise, some patches to the runtime
    // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
    sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();
}

fn init_leds(
    led_stripe: &mut Ws2812Esp32Rmt,
    builtin_led: &mut Ws2812Esp32Rmt,
) -> Result<(), Box<dyn Error>> {
    led_stripe.write([RGB8::default(); config::AIRPORTS.len()])?;
    builtin_led.write([RGB8::default()])?;

    Ok(())
}
