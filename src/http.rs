use embedded_svc::http::Method;
use embedded_svc::http::client::Client;
use embedded_svc::io::Read;
use esp_idf_svc::http::client::{Configuration, EspHttpConnection};
use esp_idf_svc::io::EspIOError;

pub struct HttpResponse {
    pub code: u16,
    pub payload: Vec<u8>,
}

pub fn get(url: &str) -> Result<HttpResponse, EspIOError> {
    let connection = EspHttpConnection::new(&Configuration {
        use_global_ca_store: true,
        crt_bundle_attach: Some(esp_idf_svc::sys::esp_crt_bundle_attach),
        ..Default::default()
    })?;

    let mut client = Client::wrap(connection);
    let headers = [("accept", "text/plain")];
    let request = client.request(Method::Get, url, &headers)?;

    let response = request.submit()?;
    let status = response.status();
    log::info!("Response code: {status}");

    let mut payload: Vec<u8> = Vec::new();
    let mut buf = [0_u8; 256];
    let mut reader = response;
    loop {
        let size = Read::read(&mut reader, &mut buf)?;
        if size == 0 {
            break;
        }
        payload.extend_from_slice(&buf[..size]);
    }

    Ok(HttpResponse {
        code: status,
        payload,
    })
}
