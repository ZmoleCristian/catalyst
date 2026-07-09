#![cfg(target_arch = "wasm32")]

use gloo_net::http::Request;
use serde::{de::DeserializeOwned, Serialize};

use crate::{
    cfg,
    meltdown::{MeltDown, MeltType},
    structs::vendored::leptos::WireError,
};

fn with_base(path: &str) -> String {
    cfg().with_base(path)
}

async fn parse_or_envelope_error<T: DeserializeOwned>(resp: gloo_net::http::Response) -> Result<T, MeltDown> {
    if (200..300).contains(&resp.status()) {
        match resp.json::<T>().await {
            Ok(v) => Ok(v),
            Err(e) => Err(MeltDown::new(MeltType::DeserializationFailed, format!("response decode: {}", e))),
        }
    } else {
        match resp.json::<WireError>().await {
            Ok(wire) => Err(wire.into_meltdown()),
            Err(e) => Err(MeltDown::new(MeltType::ExternalServiceError, format!("non-2xx response and envelope decode failed: {}", e))),
        }
    }
}

pub async fn get_json<T: DeserializeOwned>(path: &str) -> Result<T, MeltDown> {
    let path = &with_base(path);
    let resp = match Request::get(path).send().await {
        Ok(r) => r,
        Err(e) => return Err(MeltDown::new(MeltType::ExternalServiceError, format!("GET {}: {}", path, e))),
    };
    parse_or_envelope_error(resp).await
}

pub async fn post_json<B: Serialize + ?Sized, T: DeserializeOwned>(path: &str, body: &B) -> Result<T, MeltDown> {
    let path = &with_base(path);
    let req = match Request::post(path).json(body) {
        Ok(r) => r,
        Err(e) => return Err(MeltDown::new(MeltType::SerializationFailed, format!("POST {}: encode: {}", path, e))),
    };
    let resp = match req.send().await {
        Ok(r) => r,
        Err(e) => return Err(MeltDown::new(MeltType::ExternalServiceError, format!("POST {}: {}", path, e))),
    };
    parse_or_envelope_error(resp).await
}

pub async fn patch_json<B: Serialize + ?Sized, T: DeserializeOwned>(path: &str, body: &B) -> Result<T, MeltDown> {
    let path = &with_base(path);
    let req = match Request::patch(path).json(body) {
        Ok(r) => r,
        Err(e) => return Err(MeltDown::new(MeltType::SerializationFailed, format!("PATCH {}: encode: {}", path, e))),
    };
    let resp = match req.send().await {
        Ok(r) => r,
        Err(e) => return Err(MeltDown::new(MeltType::ExternalServiceError, format!("PATCH {}: {}", path, e))),
    };
    parse_or_envelope_error(resp).await
}

pub async fn delete(path: &str) -> Result<(), MeltDown> {
    let path = &with_base(path);
    let resp = match Request::delete(path).send().await {
        Ok(r) => r,
        Err(e) => return Err(MeltDown::new(MeltType::ExternalServiceError, format!("DELETE {}: {}", path, e))),
    };
    if (200..300).contains(&resp.status()) {
        Ok(())
    } else {
        match resp.json::<WireError>().await {
            Ok(wire) => Err(wire.into_meltdown()),
            Err(decode_err) => Err(MeltDown::new(MeltType::ExternalServiceError, format!("DELETE {}: non-2xx; envelope decode: {}", path, decode_err))),
        }
    }
}

pub async fn post_unit(path: &str) -> Result<(), MeltDown> {
    let path = &with_base(path);
    let resp = match Request::post(path).send().await {
        Ok(r) => r,
        Err(e) => return Err(MeltDown::new(MeltType::ExternalServiceError, format!("POST {}: {}", path, e))),
    };
    if (200..300).contains(&resp.status()) {
        Ok(())
    } else {
        match resp.json::<WireError>().await {
            Ok(wire) => Err(wire.into_meltdown()),
            Err(decode_err) => Err(MeltDown::new(MeltType::ExternalServiceError, format!("POST {}: non-2xx; envelope decode: {}", path, decode_err))),
        }
    }
}
