//! The shared player database at `/api/players` (`api/players.js`): a list of names anyone can add to or delete
//! from.

use gloo_net::http::Request;
use serde::Deserialize;

const PLAYERS_URL: &str = "/api/players";

pub enum ApiError {
    /// No connection: the caller keeps the change on this device.
    Offline,
    /// The server answered with an error, in its own words when it gave some.
    Server(Option<String>),
}

#[derive(Deserialize)]
struct SavedName {
    name: String,
}

#[derive(Deserialize)]
struct ErrorBody {
    error: Option<String>,
}

async fn error_from(response: gloo_net::http::Response) -> ApiError {
    let message = response
        .json::<ErrorBody>()
        .await
        .ok()
        .and_then(|body| body.error);
    ApiError::Server(message)
}

pub async fn list() -> Result<Vec<String>, ApiError> {
    let response = Request::get(PLAYERS_URL)
        .send()
        .await
        .map_err(|_| ApiError::Offline)?;
    if !response.ok() {
        return Err(error_from(response).await);
    }
    response.json().await.map_err(|_| ApiError::Server(None))
}

/// Saves a name and returns it as the database keeps it (an existing name keeps its spelling).
pub async fn save(name: &str) -> Result<String, ApiError> {
    let request = Request::post(PLAYERS_URL)
        .json(&serde_json::json!({ "name": name }))
        .map_err(|_| ApiError::Server(None))?;
    let response = request.send().await.map_err(|_| ApiError::Offline)?;
    if !response.ok() {
        return Err(error_from(response).await);
    }
    response
        .json::<SavedName>()
        .await
        .map(|saved| saved.name)
        .map_err(|_| ApiError::Server(None))
}

pub async fn delete(name: &str) -> Result<(), ApiError> {
    let url = format!("{PLAYERS_URL}?name={}", js_sys::encode_uri_component(name));
    let response = Request::delete(&url)
        .send()
        .await
        .map_err(|_| ApiError::Offline)?;
    if !response.ok() {
        return Err(error_from(response).await);
    }
    Ok(())
}
