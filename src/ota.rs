use crate::http::HttpResponse;
use crate::{config, http};
use embedded_svc::ota::SlotState;
use esp_idf_svc::ota::EspOta;
use esp_idf_svc::sys;
use semver::Version;
use serde::Deserialize;
use std::error::Error;
use std::ffi::CString;

const OTA_ASSET_NAME: &str = concat!("metar-map-", env!("MCU"), "-ota.bin");

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    assets: Vec<GitHubReleaseAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubReleaseAsset {
    name: String,
    browser_download_url: String,
}

pub fn update_firmware() -> Result<(), Box<dyn Error>> {
    let release = get_latest_github_release()?;
    let release_tag = &release.tag_name;

    let release_version = Version::parse(release_tag.strip_prefix('v').unwrap_or(release_tag))?;
    let current_version = Version::parse(env!("CARGO_PKG_VERSION"))?;

    log::debug!("Received GitHub release: {release:#?}");

    if release_version.cmp_precedence(&current_version).is_le() {
        log::info!("Firmware is up to date ({current_version})");
        return Ok(());
    }

    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name == OTA_ASSET_NAME)
        .ok_or("Compatible OTA firmware not found")?;

    log::info!(
        "Firmware update available: {current_version} -> {}",
        release_version
    );

    install_firmware(&asset.browser_download_url)
}

pub fn confirm_firmware() -> Result<(), Box<dyn Error>> {
    let mut ota = EspOta::new()?;
    let running_slot = ota.get_running_slot()?;

    if running_slot.state == SlotState::Unverified {
        ota.mark_running_slot_valid()?;
        log::info!("Firmware update confirmed");
    }

    Ok(())
}

fn get_latest_github_release() -> Result<GitHubRelease, Box<dyn Error>> {
    let headers = &[("Accept", "application/vnd.github+json")];
    match http::get(config::OTA_GITHUB_LATEST_RELEASE_URL, headers) {
        Ok(HttpResponse { code: 200, payload }) => serde_json::from_slice(&payload)
            .map_err(|err| format!("Unable to parse GitHub release data. {err}").into()),
        Ok(HttpResponse { code, payload }) => {
            let body = String::from_utf8_lossy(&payload);
            Err(format!("GitHub API returned HTTP {code}. {body}").into())
        }
        Err(err) => Err(format!("Unable to fetch the latest GitHub release. {err}").into()),
    }
}

fn install_firmware(url: &str) -> Result<(), Box<dyn Error>> {
    let url = CString::new(url)?;
    let config = sys::esp_http_client_config_t {
        url: url.as_ptr(),
        crt_bundle_attach: Some(sys::esp_crt_bundle_attach),
        timeout_ms: 15_000,
        buffer_size_tx: 2048,
        ..Default::default()
    };

    let ota_config = sys::esp_https_ota_config_t {
        http_config: &config,
        ..Default::default()
    };

    sys::esp!(unsafe { sys::esp_https_ota(&ota_config) })?;
    esp_idf_svc::hal::reset::restart();
}
