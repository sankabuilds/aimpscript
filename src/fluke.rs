use serde::{Deserialize, Serialize};
use strum::{Display, EnumString};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum FlukeError {
    #[error("Reqwest error: {0}")]
    ReqwestError(#[from] reqwest::Error),

    #[error("Server is not online: {0}")]
    ServerDown(reqwest::Error),

    #[error("serde_json error: {0}")]
    SerdeJsonError(#[from] serde_json::Error),
}

const FLUKE_HOST_HTTP: &str = "http://127.0.0.1:3553";

#[derive(Debug, Display, EnumString)]
enum Endpoint {
    #[strum(serialize = "/player/state")]
    State,
}

impl Endpoint {
    fn state() -> String {
        format!("{}{}", FLUKE_HOST_HTTP, Endpoint::State)
    }
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerState {
    pub duration: i64,
    pub mute: bool,
    pub position: i64,
    pub repeat: bool,
    pub shuffle: bool,
    pub state: i64,
    pub volume: i64,
}

pub fn ping() -> Result<PlayerState, FlukeError> {
    let response = reqwest::blocking::get(Endpoint::state()).map_err(|err| {
        if err.is_connect() {
            FlukeError::ServerDown(err)
        } else {
            err.into()
        }
    })?;

    Ok(serde_json::from_str(&response.text()?)?)
}
