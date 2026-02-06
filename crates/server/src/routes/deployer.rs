//! DEV信誉系统 API 路由

use actix_web::{get, web, HttpResponse, Responder};
use common::Chain;
use serde::{Deserialize, Serialize};

use crate::AppState;

/// DEV信誉响应
#[derive(Debug, Serialize)]
pub struct DeployerReputationResponse {
    pub address: String,
    pub chain: String,
    pub total_deployments: u32,
    pub successful_tokens: u32,
    pub rugged_tokens: u32,
    pub success_rate: f64,
    pub rug_rate: f64,
    pub reputation_score: f64,
    pub dev_type: String,
    pub risk_level: String,
    pub is_blacklisted: bool,
    pub is_whitelisted: bool,
    pub first_deployment_at: Option<String>,
    pub last_deployment_at: Option<String>,
    pub warnings: Vec<String>,
}

/// 获取DEV信誉
#[get("/api/deployer/{chain}/{address}")]
pub async fn get_deployer_reputation(
    path: web::Path<(String, String)>,
    state: web::Data<AppState>,
) -> impl Responder {
    let (chain_str, address) = path.into_inner();

    let chain = match Chain::from_str(&chain_str) {
        Some(c) => c,
        None => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Invalid chain",
                "message": format!("Unsupported chain: {}", chain_str)
            }));
        }
    };

    match state.repo.get_deployer_reputation(&address, chain).await {
        Ok(Some(rep)) => {
            let risk_level = determine_risk_level(&rep);
            let warnings = generate_warnings(&rep);
            let response = DeployerReputationResponse {
                address: rep.address,
                chain: chain_str,
                total_deployments: rep.total_deployments,
                successful_tokens: rep.successful_tokens,
                rugged_tokens: rep.rugged_tokens,
                success_rate: rep.success_rate,
                rug_rate: rep.rug_rate,
                reputation_score: rep.reputation_score,
                dev_type: rep.dev_type.as_str().to_string(),
                risk_level,
                is_blacklisted: rep.is_blacklisted,
                is_whitelisted: rep.is_whitelisted,
                first_deployment_at: rep.first_deployment_at.map(|dt| dt.to_rfc3339()),
                last_deployment_at: rep.last_deployment_at.map(|dt| dt.to_rfc3339()),
                warnings,
            };
            HttpResponse::Ok().json(response)
        }
        Ok(None) => {
            // 新DEV，无记录
            let response = DeployerReputationResponse {
                address: address.clone(),
                chain: chain_str,
                total_deployments: 0,
                successful_tokens: 0,
                rugged_tokens: 0,
                success_rate: 0.0,
                rug_rate: 0.0,
                reputation_score: 0.0,
                dev_type: "new".to_string(),
                risk_level: "unknown".to_string(),
                is_blacklisted: false,
                is_whitelisted: false,
                first_deployment_at: None,
                last_deployment_at: None,
                warnings: vec!["新DEV，无历史记录，请谨慎".to_string()],
            };
            HttpResponse::Ok().json(response)
        }
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Database error",
            "message": e.to_string()
        })),
    }
}

fn determine_risk_level(rep: &db::models::DeployerReputation) -> String {
    use db::models::DeployerType;

    match rep.dev_type {
        DeployerType::Rugger => "critical".to_string(),
        DeployerType::SerialDeployer => "high".to_string(),
        DeployerType::New => "unknown".to_string(),
        DeployerType::Quality => {
            if rep.reputation_score >= 50.0 {
                "low".to_string()
            } else {
                "medium".to_string()
            }
        }
        DeployerType::Normal => {
            if rep.reputation_score >= 30.0 {
                "medium".to_string()
            } else {
                "high".to_string()
            }
        }
    }
}

fn generate_warnings(rep: &db::models::DeployerReputation) -> Vec<String> {
    use db::models::DeployerType;

    let mut warnings = Vec::new();

    match rep.dev_type {
        DeployerType::Rugger => {
            warnings.push(format!("高风险DEV：跑路率 {:.1}%", rep.rug_rate));
        }
        DeployerType::SerialDeployer => {
            warnings.push("连续发盘者：大量部署，成功率极低".to_string());
        }
        DeployerType::New => {
            warnings.push("新DEV：无历史记录，请谨慎".to_string());
        }
        _ => {}
    }

    if rep.is_blacklisted {
        warnings.push("该DEV已被加入黑名单".to_string());
    }

    warnings
}

/// DEV代币响应
#[derive(Debug, Serialize)]
pub struct DeployerTokenResponse {
    pub token_address: String,
    pub token_symbol: Option<String>,
    pub token_name: Option<String>,
    pub max_market_cap: f64,
    pub current_market_cap: f64,
    pub is_rugged: bool,
    pub rug_type: Option<String>,
    pub deployed_at: String,
    pub rugged_at: Option<String>,
}

/// 获取DEV部署的代币列表
#[get("/api/deployer/{chain}/{address}/tokens")]
pub async fn get_deployer_tokens(
    path: web::Path<(String, String)>,
    query: web::Query<DeployerTokensQuery>,
    state: web::Data<AppState>,
) -> impl Responder {
    let (chain_str, address) = path.into_inner();

    let chain = match Chain::from_str(&chain_str) {
        Some(c) => c,
        None => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Invalid chain",
                "message": format!("Unsupported chain: {}", chain_str)
            }));
        }
    };

    let limit = query.limit.unwrap_or(50);

    match state
        .repo
        .get_deployer_tokens(&address, Some(chain), Some(limit))
        .await
    {
        Ok(tokens) => {
            let response: Vec<DeployerTokenResponse> = tokens
                .into_iter()
                .map(|t| DeployerTokenResponse {
                    token_address: t.token_address,
                    token_symbol: t.token_symbol,
                    token_name: t.token_name,
                    max_market_cap: t.max_market_cap,
                    current_market_cap: t.current_market_cap,
                    is_rugged: t.is_rugged,
                    rug_type: t.rug_type,
                    deployed_at: t.deployed_at.to_rfc3339(),
                    rugged_at: t.rugged_at.map(|dt| dt.to_rfc3339()),
                })
                .collect();

            HttpResponse::Ok().json(serde_json::json!({
                "deployer": address,
                "chain": chain_str,
                "tokens": response,
                "total": response.len()
            }))
        }
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Database error",
            "message": e.to_string()
        })),
    }
}

/// DEV代币查询参数
#[derive(Debug, Deserialize)]
pub struct DeployerTokensQuery {
    pub limit: Option<u32>,
    pub include_rugged: Option<bool>,
}

/// 黑名单查询参数
#[derive(Debug, Deserialize)]
pub struct BlacklistQuery {
    pub chain: Option<String>,
    pub limit: Option<u32>,
}

/// 获取黑名单DEV
#[get("/api/deployer/blacklist")]
pub async fn get_blacklist(
    query: web::Query<BlacklistQuery>,
    state: web::Data<AppState>,
) -> impl Responder {
    let chain = query.chain.as_ref().and_then(|c| Chain::from_str(c));
    let limit = query.limit.unwrap_or(100);

    match state
        .repo
        .get_blacklisted_deployers(chain, Some(limit))
        .await
    {
        Ok(deployers) => {
            let response: Vec<BlacklistEntryResponse> = deployers
                .into_iter()
                .map(|d| BlacklistEntryResponse {
                    address: d.address,
                    chain: d.chain.display_name().to_lowercase(),
                    rug_rate: d.rug_rate,
                    rugged_tokens: d.rugged_tokens,
                    total_deployments: d.total_deployments,
                    reputation_score: d.reputation_score,
                })
                .collect();

            HttpResponse::Ok().json(serde_json::json!({
                "blacklist": response,
                "total": response.len()
            }))
        }
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Database error",
            "message": e.to_string()
        })),
    }
}

/// 黑名单条目响应
#[derive(Debug, Serialize)]
pub struct BlacklistEntryResponse {
    pub address: String,
    pub chain: String,
    pub rug_rate: f64,
    pub rugged_tokens: u32,
    pub total_deployments: u32,
    pub reputation_score: f64,
}

/// 白名单查询参数
#[derive(Debug, Deserialize)]
pub struct WhitelistQuery {
    pub chain: Option<String>,
    pub limit: Option<u32>,
}

/// 获取白名单DEV
#[get("/api/deployer/whitelist")]
pub async fn get_whitelist(
    query: web::Query<WhitelistQuery>,
    state: web::Data<AppState>,
) -> impl Responder {
    let chain = query.chain.as_ref().and_then(|c| Chain::from_str(c));
    let limit = query.limit.unwrap_or(100);

    match state
        .repo
        .get_whitelisted_deployers(chain, Some(limit))
        .await
    {
        Ok(deployers) => {
            let response: Vec<WhitelistEntryResponse> = deployers
                .into_iter()
                .map(|d| WhitelistEntryResponse {
                    address: d.address,
                    chain: d.chain.display_name().to_lowercase(),
                    success_rate: d.success_rate,
                    successful_tokens: d.successful_tokens,
                    total_deployments: d.total_deployments,
                    reputation_score: d.reputation_score,
                })
                .collect();

            HttpResponse::Ok().json(serde_json::json!({
                "whitelist": response,
                "total": response.len()
            }))
        }
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Database error",
            "message": e.to_string()
        })),
    }
}

/// 白名单条目响应
#[derive(Debug, Serialize)]
pub struct WhitelistEntryResponse {
    pub address: String,
    pub chain: String,
    pub success_rate: f64,
    pub successful_tokens: u32,
    pub total_deployments: u32,
    pub reputation_score: f64,
}
