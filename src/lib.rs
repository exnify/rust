//! Official Rust client for the Exnify currency API.

use reqwest::blocking::Client as HttpClient;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;

const DEFAULT_BASE_URL: &str = "https://api.exnify.com";

#[derive(Debug, Clone, Copy)]
pub enum HistoryRange {
    OneDay,
    SevenDays,
    ThirtyDays,
    OneYear,
    FiveYears,
    TenYears,
}

impl HistoryRange {
    fn as_str(self) -> &'static str {
        match self {
            Self::OneDay => "1d",
            Self::SevenDays => "7d",
            Self::ThirtyDays => "30d",
            Self::OneYear => "1y",
            Self::FiveYears => "5y",
            Self::TenYears => "10y",
        }
    }
}

#[derive(Debug, Deserialize)]
struct ApiErrorBody {
    message: Option<String>,
    code: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ApiResponse {
    success: bool,
    data: Value,
    meta: Option<HashMap<String, Value>>,
    error: Option<ApiErrorBody>,
}

#[derive(Debug, Clone)]
pub struct ApiResult {
    pub data: Value,
    pub meta: Option<HashMap<String, Value>>,
}

#[derive(Debug)]
pub struct ExnifyError {
    pub message: String,
    pub status: u16,
    pub code: Option<String>,
}

impl std::fmt::Display for ExnifyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ExnifyError {}

pub struct Exnify {
    api_key: String,
    base_url: String,
    http: HttpClient,
}

impl Exnify {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::with_base_url(api_key, DEFAULT_BASE_URL)
    }

    pub fn with_base_url(api_key: impl Into<String>, base_url: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http: HttpClient::new(),
        }
    }

    fn request(&self, path: &str, params: &[(&str, &str)]) -> Result<ApiResult, ExnifyError> {
        let url = format!("{}{}", self.base_url, path);
        let mut req = self.http.get(&url).header("X-Api-Key", &self.api_key);
        if !params.is_empty() {
            req = req.query(params);
        }

        let res = req.send().map_err(|e| ExnifyError {
            message: e.to_string(),
            status: 0,
            code: None,
        })?;

        let status = res.status();
        let body: ApiResponse = res.json().map_err(|e| ExnifyError {
            message: e.to_string(),
            status: status.as_u16(),
            code: None,
        })?;

        if !status.is_success() || !body.success {
            let message = body
                .error
                .as_ref()
                .and_then(|e| e.message.clone())
                .unwrap_or_else(|| format!("Request failed with status {}", status.as_u16()));
            let code = body.error.and_then(|e| e.code);
            return Err(ExnifyError {
                message,
                status: status.as_u16(),
                code,
            });
        }

        Ok(ApiResult {
            data: body.data,
            meta: body.meta,
        })
    }

    pub fn status(&self) -> Result<ApiResult, ExnifyError> {
        self.request("/v1/status", &[])
    }

    pub fn currencies(&self) -> Result<ApiResult, ExnifyError> {
        self.request("/v1/currencies", &[])
    }

    pub fn symbols(&self) -> Result<ApiResult, ExnifyError> {
        self.currencies()
    }

    pub fn latest(&self, base: Option<&str>) -> Result<ApiResult, ExnifyError> {
        match base {
            Some(base) => self.request("/v1/latest", &[("base", base)]),
            None => self.request("/v1/latest", &[]),
        }
    }

    pub fn popular(&self) -> Result<ApiResult, ExnifyError> {
        self.request("/v1/popular", &[])
    }

    pub fn convert(&self, from: &str, to: &str, amount: f64) -> Result<ApiResult, ExnifyError> {
        let amount_str = amount.to_string();
        self.request(
            "/v1/convert",
            &[
                ("from", from),
                ("to", to),
                ("amount", &amount_str),
            ],
        )
    }

    pub fn history(
        &self,
        from: &str,
        to: &str,
        start: &str,
        end: &str,
    ) -> Result<ApiResult, ExnifyError> {
        self.request(
            "/v1/history",
            &[("from", from), ("to", to), ("start", start), ("end", end)],
        )
    }

    pub fn history_range(
        &self,
        from: &str,
        to: &str,
        range: HistoryRange,
    ) -> Result<ApiResult, ExnifyError> {
        self.request(
            "/v1/history/range",
            &[("from", from), ("to", to), ("range", range.as_str())],
        )
    }
}
