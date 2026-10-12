use crate::HttpBackend;
use accounting_api::{ApiError, ErrorCode};
use accounting_backend::StorageError;
use accounting_core::{AccountingError, AccountingResult};
use reqwest::{Method, Response, StatusCode};
use serde::de::DeserializeOwned;
use serde::Serialize;

impl HttpBackend {
    /// 200 -> Some(T); 404 whose body is an ApiError with code NOT_FOUND -> None; else Err.
    pub(crate) async fn get_opt<T: DeserializeOwned>(
        &self,
        path: &str,
    ) -> AccountingResult<Option<T>> {
        let url = self.url(path);
        let resp = self.dispatch(self.client().get(&url), &url).await?;
        let status = resp.status();
        let body = read_body(resp, &url).await?;
        if status.is_success() {
            return decode(path, &body).map(Some);
        }
        match serde_json::from_str::<ApiError>(&body) {
            Ok(api) if api.code == ErrorCode::NotFound => Ok(None),
            _ => Err(map_error_response(status, &body)),
        }
    }

    pub(crate) async fn get_list<T: DeserializeOwned, Q: Serialize + ?Sized>(
        &self,
        path: &str,
        query: &Q,
    ) -> AccountingResult<Vec<T>> {
        let url = self.url(path);
        let resp = self
            .dispatch(self.client().get(&url).query(query), &url)
            .await?;
        self.read_json(resp, path, &url).await
    }

    pub(crate) async fn send_json<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: &B,
    ) -> AccountingResult<T> {
        let url = self.url(path);
        let resp = self
            .dispatch(self.client().request(method, &url).json(body), &url)
            .await?;
        self.read_json(resp, path, &url).await
    }

    /// Any 2xx; the response body is ignored.
    pub(crate) async fn send_unit<B: Serialize + ?Sized>(
        &self,
        method: Method,
        path: &str,
        body: &B,
    ) -> AccountingResult<()> {
        let url = self.url(path);
        let resp = self
            .dispatch(self.client().request(method, &url).json(body), &url)
            .await?;
        let status = resp.status();
        let body = read_body(resp, &url).await?;
        if status.is_success() {
            Ok(())
        } else {
            Err(map_error_response(status, &body))
        }
    }

    async fn dispatch(
        &self,
        request: reqwest::RequestBuilder,
        url: &str,
    ) -> AccountingResult<Response> {
        request.send().await.map_err(|e| transport_error(url, &e))
    }

    async fn read_json<T: DeserializeOwned>(
        &self,
        resp: Response,
        path: &str,
        url: &str,
    ) -> AccountingResult<T> {
        let status = resp.status();
        let body = read_body(resp, url).await?;
        if status.is_success() {
            decode(path, &body)
        } else {
            Err(map_error_response(status, &body))
        }
    }
}

async fn read_body(resp: Response, url: &str) -> AccountingResult<String> {
    resp.text().await.map_err(|e| transport_error(url, &e))
}

fn decode<T: DeserializeOwned>(path: &str, body: &str) -> AccountingResult<T> {
    serde_json::from_str(body).map_err(|e| decode_error(path, &e))
}

pub(crate) fn map_error_response(status: StatusCode, body: &str) -> AccountingError {
    match serde_json::from_str::<ApiError>(body) {
        Ok(api) => AccountingError::from(api),
        Err(_) if status == StatusCode::NOT_FOUND => StorageError::Unsupported(
            "the server has no route for this operation; upgrade accounting-server",
        )
        .into(),
        Err(_) => StorageError::Corrupt(format!("HTTP {status} with a non-API error body")).into(),
    }
}

pub(crate) fn transport_error(url: &str, err: &reqwest::Error) -> AccountingError {
    StorageError::Unavailable(format!("{url}: {err}")).into()
}

pub(crate) fn decode_error(path: &str, err: &serde_json::Error) -> AccountingError {
    StorageError::Corrupt(format!("decoding the response of {path}: {err}")).into()
}
