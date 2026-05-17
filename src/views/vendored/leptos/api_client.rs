#[cfg(target_arch = "wasm32")]
use crate::meltdown::{MeltDown, MeltType};
#[cfg(target_arch = "wasm32")]
use crate::structs::vendored::leptos::MeltDownEnvelope;
#[cfg(target_arch = "wasm32")]
use serde::{de::DeserializeOwned, Serialize};

#[cfg(target_arch = "wasm32")]
pub async fn get_json<T: DeserializeOwned>(path: &str) -> ::std::result::Result<T, MeltDown> {
    let response = match ::gloo_net::http::Request::get(path).send().await {
        Ok(r) => r,
        Err(net_err) => return Err(network_error(net_err)),
    };
    decode_response(response).await
}

#[cfg(target_arch = "wasm32")]
pub async fn post_json<I: Serialize, T: DeserializeOwned>(path: &str, input: &I) -> ::std::result::Result<T, MeltDown> {
    let request = match ::gloo_net::http::Request::post(path).json(input) {
        Ok(req) => req,
        Err(json_err) => return Err(serialize_error(json_err)),
    };
    let response = match request.send().await {
        Ok(r) => r,
        Err(net_err) => return Err(network_error(net_err)),
    };
    decode_response(response).await
}

#[cfg(target_arch = "wasm32")]
pub async fn patch_json<I: Serialize, T: DeserializeOwned>(path: &str, input: &I) -> ::std::result::Result<T, MeltDown> {
    let request = match ::gloo_net::http::Request::patch(path).json(input) {
        Ok(req) => req,
        Err(json_err) => return Err(serialize_error(json_err)),
    };
    let response = match request.send().await {
        Ok(r) => r,
        Err(net_err) => return Err(network_error(net_err)),
    };
    decode_response(response).await
}

#[cfg(target_arch = "wasm32")]
pub async fn delete(path: &str) -> ::std::result::Result<(), MeltDown> {
    let response = match ::gloo_net::http::Request::delete(path).send().await {
        Ok(r) => r,
        Err(net_err) => return Err(network_error(net_err)),
    };
    if status_is_success(response.status()) {
        return Ok(());
    }
    Err(http_error(response).await)
}

#[cfg(target_arch = "wasm32")]
async fn decode_response<T: DeserializeOwned>(response: ::gloo_net::http::Response) -> ::std::result::Result<T, MeltDown> {
    if !status_is_success(response.status()) {
        return Err(http_error(response).await);
    }
    match response.json::<T>().await {
        Ok(value) => Ok(value),
        Err(decode_err) => Err(MeltDown::new(MeltType::DeserializationFailed, format!("failed to decode response body: {}", decode_err))),
    }
}

#[cfg(target_arch = "wasm32")]
async fn http_error(response: ::gloo_net::http::Response) -> MeltDown {
    let status = response.status();
    let body = match response.text().await {
        Ok(b) => b,
        Err(read_err) => {
            crate::cata_log!(Error, format!("api_client: failed to read response body: {}", read_err));
            format!("<failed to read body: {}>", read_err)
        }
    };
    match ::serde_json::from_str::<MeltDownEnvelope>(&body) {
        Ok(parsed) => MeltDown::new(parsed.melt_type_to_meltdown(), parsed.details).with_inline_message(parsed.message),
        Err(parse_err) => {
            drop(parse_err);
            MeltDown::new(MeltType::ExternalServiceError, format!("HTTP {}: {}", status, body))
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn network_error(err: ::gloo_net::Error) -> MeltDown {
    MeltDown::new(MeltType::ExternalServiceError, format!("network error: {}", err))
}

#[cfg(target_arch = "wasm32")]
fn serialize_error(err: ::gloo_net::Error) -> MeltDown {
    MeltDown::new(MeltType::SerializationFailed, format!("failed to encode request body: {}", err))
}

#[cfg(target_arch = "wasm32")]
fn status_is_success(status: u16) -> bool {
    status >= 200 && status < 300
}

