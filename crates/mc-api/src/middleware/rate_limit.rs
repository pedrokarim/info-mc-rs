use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, Extension};
use axum::http::{HeaderMap, Request, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use sha2::{Digest, Sha256};
use tokio::sync::Mutex;

/// En-tête par lequel un partenaire (le bot Discord Ascencia, par exemple) présente sa clé.
pub const PARTNER_KEY_HEADER: &str = "x-mcinfo-key";

const DEFAULT_MAX: usize = 100;
const DEFAULT_PARTNER_MAX: usize = 3000;
const DEFAULT_WINDOW_SECS: u64 = 60;

/// Compteur auquel une requête est imputée : l'IP du client, ou la clé partenaire
/// (repérée par sa position dans `MCINFO_PARTNER_KEYS`, jamais par sa valeur).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Bucket {
    Ip(IpAddr),
    Partner(usize),
}

/// Limiteur en mémoire, à fenêtre glissante.
///
/// Les requêtes publiques sont comptées par IP. Une requête qui porte une clé partenaire
/// connue est comptée à part, par clé, avec sa propre limite.
#[derive(Clone)]
pub struct RateLimiter {
    inner: Arc<Mutex<HashMap<Bucket, VecDeque<Instant>>>>,
    max_requests: usize,
    partner_max_requests: usize,
    window: Duration,
    /// Empreintes SHA-256 des clés partenaires : on ne garde pas les clés en clair.
    partner_key_hashes: Arc<Vec<[u8; 32]>>,
}

impl RateLimiter {
    pub fn new(max_requests: usize, window: Duration) -> Self {
        Self {
            inner: Arc::new(Mutex::new(HashMap::new())),
            max_requests,
            partner_max_requests: DEFAULT_PARTNER_MAX,
            window,
            partner_key_hashes: Arc::new(Vec::new()),
        }
    }

    /// Ajoute les clés partenaires et leur limite propre.
    pub fn with_partners(mut self, keys: &[String], partner_max_requests: usize) -> Self {
        self.partner_key_hashes = Arc::new(keys.iter().map(|k| sha256(k.as_bytes())).collect());
        self.partner_max_requests = partner_max_requests;
        self
    }

    pub fn from_env() -> Self {
        let max_requests = env_parse("RATE_LIMIT_MAX").unwrap_or(DEFAULT_MAX);
        let window_secs = env_parse("RATE_LIMIT_WINDOW_SECS").unwrap_or(DEFAULT_WINDOW_SECS);
        let partner_max = env_parse("PARTNER_RATE_LIMIT_MAX").unwrap_or(DEFAULT_PARTNER_MAX);
        let keys = parse_partner_keys(&std::env::var("MCINFO_PARTNER_KEYS").unwrap_or_default());

        if !keys.is_empty() {
            tracing::info!(
                "{} clé(s) partenaire(s) chargée(s), limite {partner_max} requêtes / {window_secs} s",
                keys.len()
            );
        }

        Self::new(max_requests, Duration::from_secs(window_secs)).with_partners(&keys, partner_max)
    }

    /// Position de la clé dans la liste si elle est connue. Toutes les empreintes sont
    /// comparées, en temps constant, pour ne rien laisser deviner par la durée de la réponse.
    fn partner_index(&self, presented: &str) -> Option<usize> {
        if presented.is_empty() {
            return None;
        }
        let presented = sha256(presented.as_bytes());
        let mut found = None;
        for (i, known) in self.partner_key_hashes.iter().enumerate() {
            if constant_time_eq(&presented, known) && found.is_none() {
                found = Some(i);
            }
        }
        found
    }

    /// Choisit le compteur : la clé partenaire si elle est connue, sinon l'IP.
    /// Une clé inconnue ne provoque pas d'erreur : la requête suit le régime public.
    fn bucket_for(&self, headers: &HeaderMap, client_ip: IpAddr) -> Bucket {
        headers
            .get(PARTNER_KEY_HEADER)
            .and_then(|v| v.to_str().ok())
            .and_then(|key| self.partner_index(key.trim()))
            .map(Bucket::Partner)
            .unwrap_or(Bucket::Ip(client_ip))
    }

    async fn check(&self, bucket: Bucket) -> bool {
        let limit = match bucket {
            Bucket::Ip(_) => self.max_requests,
            Bucket::Partner(_) => self.partner_max_requests,
        };
        let mut map = self.inner.lock().await;
        let now = Instant::now();

        let entries = map.entry(bucket).or_default();
        while let Some(&oldest) = entries.front() {
            if now.duration_since(oldest) >= self.window {
                entries.pop_front();
            } else {
                break;
            }
        }

        if entries.len() >= limit {
            return false;
        }

        entries.push_back(now);
        true
    }
}

fn env_parse<T: std::str::FromStr>(name: &str) -> Option<T> {
    std::env::var(name).ok().and_then(|v| v.trim().parse().ok())
}

/// Lit la liste `MCINFO_PARTNER_KEYS` : valeurs séparées par des virgules, espaces ignorés.
fn parse_partner_keys(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .map(str::to_string)
        .collect()
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn constant_time_eq(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Check if IP is a trusted proxy (loopback or Docker private network).
fn is_trusted_proxy(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.octets()[0] == 172 && (16..=31).contains(&v4.octets()[1]) // Docker bridge
                || v4.octets()[0] == 10 // 10.0.0.0/8
        }
        IpAddr::V6(v6) => v6.is_loopback(),
    }
}

/// Extract real client IP from X-Forwarded-For header or fall back to ConnectInfo.
fn real_ip(headers: &axum::http::HeaderMap, connect_ip: IpAddr) -> IpAddr {
    if is_trusted_proxy(connect_ip)
        && let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok())
        && let Some(first) = xff.split(',').next()
        && let Ok(ip) = first.trim().parse::<IpAddr>()
    {
        // First IP in X-Forwarded-For is the original client
        return ip;
    }
    connect_ip
}

/// Axum middleware layer for rate limiting.
pub async fn rate_limit_middleware(
    ConnectInfo(addr): ConnectInfo<std::net::SocketAddr>,
    Extension(limiter): Extension<RateLimiter>,
    request: Request<axum::body::Body>,
    next: Next,
) -> Response {
    let path = request.uri().path();

    // Skip rate limiting for static asset routes (renders are cached & heavy to load in grids)
    if path.starts_with("/api/v1/render") || path.starts_with("/api/v1/cape/") {
        return next.run(request).await;
    }

    // Appels internes du serveur web : ils viennent tous de son IP Docker et ne doivent
    // pas entamer la limite des visiteurs. Le proxy public de SvelteKit refuse ce chemin.
    if path.starts_with("/api/v1/internal/") {
        return next.run(request).await;
    }

    let client_ip = real_ip(request.headers(), addr.ip());

    // Skip rate limiting for loopback IPs (trusted SSR calls from SvelteKit)
    if client_ip.is_loopback() {
        return next.run(request).await;
    }

    let bucket = limiter.bucket_for(request.headers(), client_ip);
    if !limiter.check(bucket).await {
        let body = serde_json::json!({
            "error": "rate_limit_exceeded",
            "message": "Too many requests. Please try again later."
        });
        return (StatusCode::TOO_MANY_REQUESTS, axum::Json(body)).into_response();
    }

    next.run(request).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    const CLIENT: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(203, 0, 113, 7));

    fn limiter(max: usize, partner_max: usize) -> RateLimiter {
        RateLimiter::new(max, Duration::from_secs(60)).with_partners(
            &["key-bot".to_string(), "key-worker".to_string()],
            partner_max,
        )
    }

    fn headers_with_key(key: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(PARTNER_KEY_HEADER, HeaderValue::from_str(key).unwrap());
        h
    }

    #[test]
    fn parses_comma_separated_keys() {
        assert_eq!(
            parse_partner_keys(" a , ,b,,  c "),
            vec!["a".to_string(), "b".to_string(), "c".to_string()]
        );
        assert!(parse_partner_keys("").is_empty());
        assert!(parse_partner_keys(" , ").is_empty());
    }

    #[test]
    fn known_key_selects_its_own_bucket() {
        let l = limiter(1, 5);
        assert_eq!(
            l.bucket_for(&headers_with_key("key-bot"), CLIENT),
            Bucket::Partner(0)
        );
        assert_eq!(
            l.bucket_for(&headers_with_key("key-worker"), CLIENT),
            Bucket::Partner(1)
        );
    }

    #[test]
    fn unknown_or_missing_key_falls_back_to_ip() {
        let l = limiter(1, 5);
        assert_eq!(
            l.bucket_for(&headers_with_key("nope"), CLIENT),
            Bucket::Ip(CLIENT)
        );
        assert_eq!(
            l.bucket_for(&headers_with_key("key-bo"), CLIENT),
            Bucket::Ip(CLIENT)
        );
        assert_eq!(
            l.bucket_for(&headers_with_key(""), CLIENT),
            Bucket::Ip(CLIENT)
        );
        assert_eq!(l.bucket_for(&HeaderMap::new(), CLIENT), Bucket::Ip(CLIENT));
    }

    #[test]
    fn no_partner_keys_means_everything_is_public() {
        let l = RateLimiter::new(1, Duration::from_secs(60));
        assert_eq!(
            l.bucket_for(&headers_with_key("key-bot"), CLIENT),
            Bucket::Ip(CLIENT)
        );
    }

    #[tokio::test]
    async fn partner_bucket_has_its_own_limit_and_counter() {
        let l = limiter(2, 4);
        let ip = Bucket::Ip(CLIENT);
        let bot = Bucket::Partner(0);
        let worker = Bucket::Partner(1);

        // L'IP épuise sa limite publique.
        assert!(l.check(ip).await);
        assert!(l.check(ip).await);
        assert!(!l.check(ip).await);

        // La clé du bot a toujours ses 4 requêtes, comptées à part de l'IP.
        for _ in 0..4 {
            assert!(l.check(bot).await);
        }
        assert!(!l.check(bot).await);

        // Chaque clé a son propre compteur.
        assert!(l.check(worker).await);
    }

    #[tokio::test]
    async fn window_expiry_frees_slots() {
        let l = RateLimiter::new(1, Duration::from_millis(30));
        let ip = Bucket::Ip(CLIENT);
        assert!(l.check(ip).await);
        assert!(!l.check(ip).await);
        tokio::time::sleep(Duration::from_millis(40)).await;
        assert!(l.check(ip).await);
    }

    #[test]
    fn constant_time_eq_matches_only_equal_digests() {
        let a = sha256(b"abc");
        let b = sha256(b"abc");
        let c = sha256(b"abd");
        assert!(constant_time_eq(&a, &b));
        assert!(!constant_time_eq(&a, &c));
    }
}
