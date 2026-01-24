//! 缓存服务

use std::collections::HashMap;
use std::sync::RwLock;
use std::time::{Duration, Instant};

/// 缓存条目
struct CacheEntry<T> {
    value: T,
    expires_at: Instant,
}

/// 内存缓存服务
pub struct CacheService<T> {
    cache: RwLock<HashMap<String, CacheEntry<T>>>,
    default_ttl: Duration,
}

impl<T: Clone> CacheService<T> {
    pub fn new(default_ttl_secs: u64) -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
            default_ttl: Duration::from_secs(default_ttl_secs),
        }
    }

    /// 获取缓存值
    pub fn get(&self, key: &str) -> Option<T> {
        let cache = self.cache.read().ok()?;
        let entry = cache.get(key)?;

        if Instant::now() < entry.expires_at {
            Some(entry.value.clone())
        } else {
            None
        }
    }

    /// 设置缓存值 (使用默认 TTL)
    pub fn set(&self, key: String, value: T) {
        self.set_with_ttl(key, value, self.default_ttl);
    }

    /// 设置缓存值 (自定义 TTL)
    pub fn set_with_ttl(&self, key: String, value: T, ttl: Duration) {
        if let Ok(mut cache) = self.cache.write() {
            cache.insert(
                key,
                CacheEntry {
                    value,
                    expires_at: Instant::now() + ttl,
                },
            );
        }
    }

    /// 删除缓存值
    pub fn remove(&self, key: &str) -> Option<T> {
        let mut cache = self.cache.write().ok()?;
        cache.remove(key).map(|e| e.value)
    }

    /// 清理过期条目
    pub fn cleanup(&self) {
        if let Ok(mut cache) = self.cache.write() {
            let now = Instant::now();
            cache.retain(|_, entry| entry.expires_at > now);
        }
    }

    /// 清空所有缓存
    pub fn clear(&self) {
        if let Ok(mut cache) = self.cache.write() {
            cache.clear();
        }
    }

    /// 获取缓存大小
    pub fn len(&self) -> usize {
        self.cache.read().map(|c| c.len()).unwrap_or(0)
    }

    /// 检查缓存是否为空
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// 多类型缓存管理器
pub struct CacheManager {
    pub addresses: CacheService<common::WalletAddress>,
    pub tokens: CacheService<common::Token>,
    pub trending: CacheService<Vec<common::TrendingToken>>,
    pub signals: CacheService<Vec<common::Signal>>,
}

impl CacheManager {
    pub fn new(
        addresses_ttl: u64,
        tokens_ttl: u64,
        trending_ttl: u64,
    ) -> Self {
        Self {
            addresses: CacheService::new(addresses_ttl),
            tokens: CacheService::new(tokens_ttl),
            trending: CacheService::new(trending_ttl),
            signals: CacheService::new(60), // 信号缓存 1 分钟
        }
    }

    /// 清理所有过期缓存
    pub fn cleanup_all(&self) {
        self.addresses.cleanup();
        self.tokens.cleanup();
        self.trending.cleanup();
        self.signals.cleanup();
    }

    /// 清空所有缓存
    pub fn clear_all(&self) {
        self.addresses.clear();
        self.tokens.clear();
        self.trending.clear();
        self.signals.clear();
    }
}

impl Default for CacheManager {
    fn default() -> Self {
        Self::new(300, 60, 30)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_basic() {
        let cache: CacheService<String> = CacheService::new(60);

        cache.set("key1".to_string(), "value1".to_string());
        assert_eq!(cache.get("key1"), Some("value1".to_string()));
        assert_eq!(cache.get("key2"), None);
    }

    #[test]
    fn test_cache_expiry() {
        let cache: CacheService<String> = CacheService::new(1);

        cache.set_with_ttl(
            "key1".to_string(),
            "value1".to_string(),
            Duration::from_millis(10),
        );

        assert_eq!(cache.get("key1"), Some("value1".to_string()));

        std::thread::sleep(Duration::from_millis(20));

        assert_eq!(cache.get("key1"), None);
    }

    #[test]
    fn test_cache_cleanup() {
        let cache: CacheService<String> = CacheService::new(1);

        cache.set_with_ttl(
            "key1".to_string(),
            "value1".to_string(),
            Duration::from_millis(10),
        );
        cache.set("key2".to_string(), "value2".to_string());

        assert_eq!(cache.len(), 2);

        std::thread::sleep(Duration::from_millis(20));
        cache.cleanup();

        assert_eq!(cache.len(), 1);
        assert_eq!(cache.get("key2"), Some("value2".to_string()));
    }
}
