//! Grok AI API 服务封装

use anyhow::Result;
use common::{AiAnalysisResponse, Token};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{debug, error};

/// Grok AI 服务
pub struct GrokService {
    client: Client,
    base_url: String,
    api_key: String,
    model: String,
}

impl GrokService {
    pub fn new(base_url: String, api_key: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            base_url,
            api_key,
            model: "grok-beta".to_string(),
        }
    }

    pub fn with_model(mut self, model: String) -> Self {
        self.model = model;
        self
    }

    /// 分析代币
    pub async fn analyze_token(
        &self,
        token: &Token,
        context: Option<&str>,
    ) -> Result<AiAnalysisResponse> {
        let prompt = self.build_token_analysis_prompt(token, context);
        let response = self.chat_completion(&prompt).await?;

        Ok(AiAnalysisResponse {
            token_address: token.address.clone(),
            chain: token.chain,
            summary: response.clone(),
            risk_assessment: self.extract_risk_assessment(&response),
            opportunity_score: self.extract_opportunity_score(&response),
            key_points: self.extract_key_points(&response),
            recommendation: self.extract_recommendation(&response),
            generated_at: chrono::Utc::now(),
        })
    }

    /// 生成交易信号分析
    pub async fn analyze_signal(
        &self,
        signal_type: &str,
        token_symbol: &str,
        wallet_grade: Option<&str>,
        amount_usd: f64,
    ) -> Result<String> {
        let prompt = format!(
            r#"分析以下链上交易信号:
信号类型: {}
代币: {}
钱包等级: {}
交易金额: ${:.2}

请简要分析这个信号的意义和潜在影响，用中文回答，控制在100字以内。"#,
            signal_type,
            token_symbol,
            wallet_grade.unwrap_or("未知"),
            amount_usd
        );

        self.chat_completion(&prompt).await
    }

    /// 聊天补全 API
    async fn chat_completion(&self, prompt: &str) -> Result<String> {
        let url = format!("{}/chat/completions", self.base_url);

        debug!("Calling Grok API: {}", url);

        let request_body = GrokChatRequest {
            model: self.model.clone(),
            messages: vec![
                GrokMessage {
                    role: "system".to_string(),
                    content:
                        "你是一个专业的加密货币分析师，擅长分析链上数据和代币风险。请用中文回答。"
                            .to_string(),
                },
                GrokMessage {
                    role: "user".to_string(),
                    content: prompt.to_string(),
                },
            ],
            temperature: 0.7,
            max_tokens: 1000,
        };

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            error!("Grok API error: {} - {}", status, text);
            anyhow::bail!("Grok API error: {}", status);
        }

        let data: GrokChatResponse = response.json().await?;
        let content = data
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_else(|| "无法生成分析".to_string());

        Ok(content)
    }

    /// 构建代币分析提示词
    fn build_token_analysis_prompt(&self, token: &Token, context: Option<&str>) -> String {
        let mut prompt = format!(
            r#"请分析以下代币:

代币信息:
- 符号: {}
- 名称: {}
- 链: {}
- 价格: ${:.8}
- 市值: ${:.2}
- 24h交易量: ${:.2}
- 24h价格变化: {:.2}%
- 持有者数量: {}
- 风险评分: {:.1}/100
- 风险等级: {}
"#,
            token.symbol,
            token.name,
            token.chain.display_name(),
            token.price_usd,
            token.market_cap,
            token.volume_24h,
            token.price_change_24h,
            token.holders,
            token.risk_score,
            token.risk_level.description()
        );

        if !token.risk_factors.is_empty() {
            prompt.push_str("\n风险因素:\n");
            for factor in &token.risk_factors {
                prompt.push_str(&format!("- {}: {}\n", factor.name, factor.description));
            }
        }

        if let Some(ctx) = context {
            prompt.push_str(&format!("\n额外背景信息:\n{}\n", ctx));
        }

        prompt.push_str(
            r#"
请提供:
1. 简要总结 (2-3句话)
2. 风险评估
3. 机会评分 (0-100)
4. 关键要点 (3-5个)
5. 投资建议

用中文回答。"#,
        );

        prompt
    }

    /// 从响应中提取风险评估
    fn extract_risk_assessment(&self, response: &str) -> String {
        // 简单提取，实际可以用更复杂的解析
        if response.contains("高风险") || response.contains("极高风险") {
            "高风险".to_string()
        } else if response.contains("中等风险") {
            "中等风险".to_string()
        } else if response.contains("低风险") {
            "低风险".to_string()
        } else {
            "需要进一步分析".to_string()
        }
    }

    /// 从响应中提取机会评分
    fn extract_opportunity_score(&self, response: &str) -> f64 {
        // 尝试从响应中提取数字评分
        let patterns = ["机会评分", "评分", "得分"];
        for pattern in patterns {
            if let Some(pos) = response.find(pattern) {
                let after = &response[pos..];
                for word in after.split_whitespace().take(5) {
                    if let Ok(score) = word.trim_matches(|c: char| !c.is_numeric()).parse::<f64>() {
                        if score >= 0.0 && score <= 100.0 {
                            return score;
                        }
                    }
                }
            }
        }
        50.0 // 默认中等评分
    }

    /// 从响应中提取关键要点
    fn extract_key_points(&self, response: &str) -> Vec<String> {
        let mut points = Vec::new();

        // 查找列表项
        for line in response.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('-') || trimmed.starts_with('•') || trimmed.starts_with('*') {
                let point =
                    trimmed.trim_start_matches(|c| c == '-' || c == '•' || c == '*' || c == ' ');
                if !point.is_empty() && point.len() < 200 {
                    points.push(point.to_string());
                }
            } else if trimmed.len() > 1
                && trimmed
                    .chars()
                    .next()
                    .map(|c| c.is_numeric())
                    .unwrap_or(false)
            {
                if let Some(pos) = trimmed.find('.') {
                    let point = trimmed[pos + 1..].trim();
                    if !point.is_empty() && point.len() < 200 {
                        points.push(point.to_string());
                    }
                }
            }
        }

        if points.is_empty() {
            points.push("请查看完整分析".to_string());
        }

        points.into_iter().take(5).collect()
    }

    /// 从响应中提取建议
    fn extract_recommendation(&self, response: &str) -> String {
        let keywords = ["建议", "推荐", "结论"];
        for keyword in keywords {
            if let Some(pos) = response.find(keyword) {
                let after = &response[pos..];
                if let Some(end) = after.find('\n').or(Some(after.len())) {
                    let rec = after[..end].trim();
                    if rec.len() > 5 {
                        return rec.to_string();
                    }
                }
            }
        }
        "请参考完整分析做出决策".to_string()
    }
}

// ==================== API 请求/响应类型 ====================

#[derive(Debug, Serialize)]
struct GrokChatRequest {
    model: String,
    messages: Vec<GrokMessage>,
    temperature: f64,
    max_tokens: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct GrokMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct GrokChatResponse {
    choices: Vec<GrokChoice>,
}

#[derive(Debug, Deserialize)]
struct GrokChoice {
    message: GrokMessage,
}
