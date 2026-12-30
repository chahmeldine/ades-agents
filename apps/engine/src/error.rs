//! Les mêmes réponses d'erreur que le moteur Python : `{statusCode, message}`.

use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::json;

#[derive(Debug)]
pub enum Error {
    /// Une demande refusée, avec la raison dite à la personne.
    Refused(String),
    /// Un fichier absent.
    Missing,
    NotFound(String),
    Forbidden(String),
}

pub type Result<T> = std::result::Result<T, Error>;

pub fn refused(message: impl Into<String>) -> Error {
    Error::Refused(message.into())
}

pub fn fail(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "statusCode": status.as_u16(), "message": message }))).into_response()
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        match self {
            Error::Refused(m) => fail(StatusCode::BAD_REQUEST, &m),
            Error::Missing => fail(StatusCode::NOT_FOUND, "Fichier introuvable"),
            Error::NotFound(m) => fail(StatusCode::NOT_FOUND, &m),
            Error::Forbidden(m) => fail(StatusCode::FORBIDDEN, &m),
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::NotFound { Error::Missing } else { Error::Refused(e.to_string()) }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        eprintln!("base de données : {e}");
        Error::Refused("Erreur interne".into())
    }
}
