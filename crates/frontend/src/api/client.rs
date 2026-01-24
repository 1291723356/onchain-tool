//! HTTP 客户端封装

use gloo_net::http::Request;
use serde::{de::DeserializeOwned, Serialize};

/// API 基础 URL
pub const API_BASE: &str = "/api";

/// API 响应包装
#[derive(Debug, Clone, serde::Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
    pub total: Option<u64>,
}

/// API 错误
#[derive(Debug, Clone)]
pub struct ApiError {
    pub message: String,
    pub status: Option<u16>,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ApiError {}

/// API 客户端
pub struct ApiClient;

impl ApiClient {
    /// GET 请求
    pub async fn get<T: DeserializeOwned>(endpoint: &str) -> Result<T, ApiError> {
        let url = format!("{}{}", API_BASE, endpoint);

        let response = Request::get(&url)
            .send()
            .await
            .map_err(|e| ApiError {
                message: format!("请求失败: {}", e),
                status: None,
            })?;

        let status = response.status();

        if !response.ok() {
            return Err(ApiError {
                message: format!("HTTP 错误: {}", status),
                status: Some(status),
            });
        }

        let api_response: ApiResponse<T> = response
            .json()
            .await
            .map_err(|e| ApiError {
                message: format!("解析响应失败: {}", e),
                status: Some(status),
            })?;

        if api_response.success {
            api_response.data.ok_or_else(|| ApiError {
                message: "响应数据为空".to_string(),
                status: Some(status),
            })
        } else {
            Err(ApiError {
                message: api_response.error.unwrap_or_else(|| "未知错误".to_string()),
                status: Some(status),
            })
        }
    }

    /// GET 请求 (带查询参数)
    pub async fn get_with_params<T: DeserializeOwned, P: Serialize>(
        endpoint: &str,
        params: &P,
    ) -> Result<T, ApiError> {
        // 将参数序列化为查询字符串
        let query_string = serde_urlencoded::to_string(params)
            .map_err(|e| ApiError {
                message: format!("序列化参数失败: {}", e),
                status: None,
            })?;

        let url = if query_string.is_empty() {
            format!("{}{}", API_BASE, endpoint)
        } else {
            format!("{}{}?{}", API_BASE, endpoint, query_string)
        };

        let response = Request::get(&url)
            .send()
            .await
            .map_err(|e| ApiError {
                message: format!("请求失败: {}", e),
                status: None,
            })?;

        let status = response.status();

        if !response.ok() {
            return Err(ApiError {
                message: format!("HTTP 错误: {}", status),
                status: Some(status),
            });
        }

        let api_response: ApiResponse<T> = response
            .json()
            .await
            .map_err(|e| ApiError {
                message: format!("解析响应失败: {}", e),
                status: Some(status),
            })?;

        if api_response.success {
            api_response.data.ok_or_else(|| ApiError {
                message: "响应数据为空".to_string(),
                status: Some(status),
            })
        } else {
            Err(ApiError {
                message: api_response.error.unwrap_or_else(|| "未知错误".to_string()),
                status: Some(status),
            })
        }
    }

    /// POST 请求
    pub async fn post<T: DeserializeOwned, B: Serialize>(
        endpoint: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        let url = format!("{}{}", API_BASE, endpoint);

        let response = Request::post(&url)
            .json(body)
            .map_err(|e| ApiError {
                message: format!("序列化请求体失败: {}", e),
                status: None,
            })?
            .send()
            .await
            .map_err(|e| ApiError {
                message: format!("请求失败: {}", e),
                status: None,
            })?;

        let status = response.status();

        if !response.ok() {
            return Err(ApiError {
                message: format!("HTTP 错误: {}", status),
                status: Some(status),
            });
        }

        let api_response: ApiResponse<T> = response
            .json()
            .await
            .map_err(|e| ApiError {
                message: format!("解析响应失败: {}", e),
                status: Some(status),
            })?;

        if api_response.success {
            api_response.data.ok_or_else(|| ApiError {
                message: "响应数据为空".to_string(),
                status: Some(status),
            })
        } else {
            Err(ApiError {
                message: api_response.error.unwrap_or_else(|| "未知错误".to_string()),
                status: Some(status),
            })
        }
    }
}
