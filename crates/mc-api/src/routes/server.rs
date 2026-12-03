use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};

use mc_protocol::{SlpConfig, SlpResponse};

use crate::error::ApiError;
use crate::routes::popular::Popularity;
use crate::state::SharedState;

#[derive(Deserialize)]
pub struct ServerQuery {
    /// "java", "bedrock", or "auto" (default)
    #[serde(default = "default_type")]
    pub r#type: String,
}

/// En mode auto, délai laissé à Java une fois que Bedrock a répondu.
const JAVA_GRACE: std::time::Duration = std::time::Duration::from_millis(1500);

fn default_type() -> String {
    "auto".to_string()
}

#[derive(Debug, Clone, Serialize)]
pub struct ServerResponse {
    pub online: bool,
    pub address: AddressInfo,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<VersionInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub players: Option<PlayersInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motd: Option<mc_motd::MotdRendered>,
    /// MOTD tel que reçu (chaîne ou composant JSON), pour le rendu en image.
    #[serde(skip)]
    pub motd_source: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favicon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<u64>,
    pub edition: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub retrieved_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub popularity: Option<Popularity>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AddressInfo {
    pub hostname: String,
    pub ip: String,
    pub port: u16,
    pub srv_record: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct VersionInfo {
    pub name: String,
    pub protocol: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlayersInfo {
    pub online: i32,
    pub max: i32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sample: Vec<PlayerSampleInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlayerSampleInfo {
    pub name: String,
    pub uuid: String,
}

pub async fn get_server(
    State(state): State<SharedState>,
    Path(address): Path<String>,
    Query(query): Query<ServerQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let response = lookup_server(&state, &address, &query.r#type).await?;
    Ok((
        [(header::CACHE_CONTROL, "public, max-age=60")],
        Json(response),
    ))
}

#[derive(Deserialize)]
pub struct CardQuery {
    #[serde(default = "default_type")]
    pub r#type: String,
    /// Échelle de l'interface du jeu, de 1 à 4 (2 par défaut : 620 × 72).
    pub scale: Option<u32>,
}

/// Le serveur en image, comme dans la liste multijoueur du jeu.
pub async fn get_server_card(
    State(state): State<SharedState>,
    Path(address): Path<String>,
    Query(query): Query<CardQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let response = lookup_server(&state, &address, &query.r#type).await?;
    let scale = query.scale.unwrap_or(2);
    let card = OwnedCard {
        name: address.trim().to_string(),
        motd: response.motd_source,
        favicon: response.favicon,
        players: response.players.map(|p| (p.online, p.max)),
        latency_ms: response.latency_ms,
        online: response.online,
    };
    card_png(card, scale).await
}

#[derive(Deserialize)]
pub struct MotdCardQuery {
    /// MOTD à codes `§` ou `&`, sur deux lignes au plus.
    pub text: String,
    /// Nom affiché au-dessus du MOTD.
    pub name: Option<String>,
    pub scale: Option<u32>,
}

/// Aperçu d'un MOTD écrit à la main, dans le cadre de la liste des serveurs.
pub async fn get_motd_card(
    Query(query): Query<MotdCardQuery>,
) -> Result<impl IntoResponse, ApiError> {
    if query.text.chars().count() > 512 {
        return Err(ApiError::InvalidAddress(
            "text must be at most 512 characters".into(),
        ));
    }
    let name = query
        .name
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| "Serveur Minecraft".to_string());
    let card = OwnedCard {
        name: name.chars().take(64).collect(),
        motd: Some(serde_json::Value::String(ampersand_codes(&query.text))),
        favicon: None,
        players: None,
        latency_ms: Some(0),
        online: true,
    };
    card_png(card, query.scale.unwrap_or(2)).await
}

/// `&` suivi d'un code de formatage devient `§`, plus simple à taper qu'un `§`. Un `&`
/// suivi d'autre chose reste du texte.
fn ampersand_codes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let is_code = chars
            .peek()
            .is_some_and(|n| "0123456789abcdefklmnorxABCDEFKLMNORX".contains(*n));
        out.push(if c == '&' && is_code { '§' } else { c });
    }
    out
}

/// Trame l'image hors des fils de tokio (quelques millisecondes de calcul) et la sert.
async fn card_png(card: OwnedCard, scale: u32) -> Result<impl IntoResponse, ApiError> {
    let png =
        tokio::task::spawn_blocking(move || mc_server_card::render_png(&card.as_card(), scale))
            .await
            .map_err(|e| ApiError::InternalError(e.to_string()))?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public, max-age=60"),
        ],
        png,
    ))
}

/// Données de l'image, possédées pour passer sur le fil de calcul.
struct OwnedCard {
    name: String,
    motd: Option<serde_json::Value>,
    favicon: Option<String>,
    players: Option<(i32, i32)>,
    latency_ms: Option<u64>,
    online: bool,
}

impl OwnedCard {
    fn as_card(&self) -> mc_server_card::ServerCard<'_> {
        mc_server_card::ServerCard {
            name: &self.name,
            motd: self.motd.as_ref(),
            favicon: self.favicon.as_deref(),
            players: self.players,
            latency_ms: self.latency_ms,
            online: self.online,
        }
    }
}

/// Interroge un serveur (ou reprend la réponse en cache) et l'enregistre dans l'index.
async fn lookup_server(
    state: &SharedState,
    address: &str,
    edition: &str,
) -> Result<ServerResponse, ApiError> {
    let address = address.trim().to_string();
    if address.is_empty() || address.len() > 253 {
        return Err(ApiError::InvalidAddress(
            "address must be 1-253 characters".into(),
        ));
    }

    let cache_key = format!("{address}:{edition}");
    if let Some(cached) = state.server_cache.get(&cache_key).await {
        return Ok((*cached).clone());
    }

    let resolved = mc_protocol::resolve_address(&address).await?;

    let now = chrono::Utc::now().to_rfc3339();
    let address_info = AddressInfo {
        hostname: resolved.hostname.clone(),
        ip: resolved.ip.clone(),
        port: resolved.port,
        srv_record: resolved.srv_found,
    };

    let response = match edition {
        "bedrock" => ping_bedrock(&resolved, address_info, &now).await,
        "java" => ping_java(&resolved, address_info, &now).await,
        _ => {
            // Java et Bedrock en même temps, Java prioritaire. Un serveur Java en ligne répond
            // sans attendre le délai du ping Bedrock ; un serveur hors ligne n'attend plus les
            // deux délais l'un après l'autre (10 s).
            let java = ping_java(&resolved, address_info.clone(), &now);
            let bedrock = ping_bedrock(&resolved, address_info, &now);
            tokio::pin!(java, bedrock);
            tokio::select! {
                java_result = &mut java => {
                    if java_result.online {
                        java_result
                    } else {
                        let bedrock_result = bedrock.await;
                        if bedrock_result.online { bedrock_result } else { java_result }
                    }
                }
                bedrock_result = &mut bedrock => {
                    if !bedrock_result.online {
                        java.await
                    } else {
                        // Bedrock répond : Java a encore un court délai (serveur des deux
                        // éditions), puis la réponse Bedrock part sans attendre ses 5 s.
                        match tokio::time::timeout(JAVA_GRACE, &mut java).await {
                            Ok(java_result) if java_result.online => java_result,
                            _ => bedrock_result,
                        }
                    }
                }
            }
        }
    };

    let response = if response.online {
        let popularity = persist_server(&state.db, &response).await;
        ServerResponse {
            popularity,
            ..response
        }
    } else {
        response
    };

    state.server_cache.insert(cache_key, response.clone()).await;
    Ok(response)
}

async fn ping_java(
    resolved: &mc_protocol::ResolvedAddress,
    address_info: AddressInfo,
    now: &str,
) -> ServerResponse {
    match mc_protocol::ping_java(
        &resolved.ip,
        resolved.port,
        &resolved.hostname,
        &SlpConfig::default(),
    )
    .await
    {
        Ok(slp) => build_java_response(slp, address_info, now),
        Err(e) => ServerResponse {
            online: false,
            address: address_info,
            version: None,
            players: None,
            motd: None,
            motd_source: None,
            favicon: None,
            latency_ms: None,
            edition: "java".to_string(),
            error: Some(format_error(&e)),
            retrieved_at: now.to_string(),
            popularity: None,
        },
    }
}

async fn ping_bedrock(
    resolved: &mc_protocol::ResolvedAddress,
    address_info: AddressInfo,
    now: &str,
) -> ServerResponse {
    let port = if resolved.port == 25565 {
        19132
    } else {
        resolved.port
    };

    match mc_protocol::ping_bedrock(&resolved.ip, port, &mc_protocol::BedrockConfig::default())
        .await
    {
        Ok(bedrock) => ServerResponse {
            online: true,
            address: AddressInfo {
                port,
                ..address_info
            },
            version: Some(VersionInfo {
                name: bedrock.version.clone(),
                protocol: bedrock.protocol_version as i32,
            }),
            players: Some(PlayersInfo {
                online: bedrock.players_online as i32,
                max: bedrock.players_max as i32,
                sample: Vec::new(),
            }),
            // Les deux lignes Bedrock passent par mc-motd, qui échappe le HTML : le MOTD
            // d'un serveur ne doit jamais arriver tel quel dans la page.
            motd: Some(mc_motd::MotdRendered {
                raw: bedrock.motd_line1.clone(),
                ..mc_motd::render_motd(&bedrock_motd_value(&bedrock))
            }),
            motd_source: Some(bedrock_motd_value(&bedrock)),
            favicon: None,
            latency_ms: Some(bedrock.latency_ms),
            edition: "bedrock".to_string(),
            error: None,
            retrieved_at: now.to_string(),
            popularity: None,
        },
        Err(e) => ServerResponse {
            online: false,
            address: AddressInfo {
                port,
                ..address_info
            },
            version: None,
            players: None,
            motd: None,
            motd_source: None,
            favicon: None,
            latency_ms: None,
            edition: "bedrock".to_string(),
            error: Some(format_error(&e)),
            retrieved_at: now.to_string(),
            popularity: None,
        },
    }
}

fn build_java_response(slp: SlpResponse, address_info: AddressInfo, now: &str) -> ServerResponse {
    // Render MOTD using mc-motd
    let motd_value = match &slp.description {
        mc_protocol::MotdComponent::Plain(s) => serde_json::Value::String(s.clone()),
        mc_protocol::MotdComponent::Component(v) => v.clone(),
    };
    let motd = mc_motd::render_motd(&motd_value);

    ServerResponse {
        online: true,
        address: address_info,
        version: Some(VersionInfo {
            name: slp.version.name,
            protocol: slp.version.protocol,
        }),
        players: Some(PlayersInfo {
            online: slp.players.online,
            max: slp.players.max,
            sample: slp
                .players
                .sample
                .into_iter()
                .map(|p| PlayerSampleInfo {
                    name: p.name,
                    uuid: p.id,
                })
                .collect(),
        }),
        motd: Some(motd),
        motd_source: Some(motd_value),
        favicon: slp.favicon,
        latency_ms: Some(slp.latency_ms),
        edition: "java".to_string(),
        error: None,
        retrieved_at: now.to_string(),
        popularity: None,
    }
}

/// Les deux lignes d'un MOTD Bedrock en une chaîne à codes `§`.
fn bedrock_motd_value(bedrock: &mc_protocol::BedrockResponse) -> serde_json::Value {
    let mut text = bedrock.motd_line1.clone();
    if let Some(line2) = bedrock.motd_line2.as_deref() {
        text.push_str("\n§r");
        text.push_str(line2);
    }
    serde_json::Value::String(text)
}

fn format_error(e: &mc_protocol::McProtocolError) -> String {
    match e {
        mc_protocol::McProtocolError::ConnectionRefused(_) => "connection_refused".to_string(),
        mc_protocol::McProtocolError::Timeout(_) => "timeout".to_string(),
        mc_protocol::McProtocolError::DnsFailure(_) => "dns_resolution_failed".to_string(),
        _ => e.to_string(),
    }
}

/// Normalize server address for use as DB key: "hostname:port"
fn normalize_address(resp: &ServerResponse) -> String {
    let default_port = if resp.edition == "bedrock" {
        19132
    } else {
        25565
    };
    if resp.address.port == default_port {
        resp.address.hostname.to_lowercase()
    } else {
        format!(
            "{}:{}",
            resp.address.hostname.to_lowercase(),
            resp.address.port
        )
    }
}

/// Upsert server into the persistent index and return popularity stats.
async fn persist_server(db: &sqlx::SqlitePool, resp: &ServerResponse) -> Option<Popularity> {
    let address = normalize_address(resp);
    let motd_clean = resp.motd.as_ref().map(|m| m.clean.as_str());
    let motd_html = resp.motd.as_ref().map(|m| m.html.as_str());
    let version_name = resp.version.as_ref().map(|v| v.name.as_str());
    let max_players = resp.players.as_ref().map(|p| p.max as i64);

    let upsert_result = sqlx::query(
        "INSERT INTO servers (address, hostname, ip, port, edition, version_name, motd_clean, motd_html, favicon, max_players, last_online_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now'))
         ON CONFLICT(address) DO UPDATE SET
            hostname = excluded.hostname,
            ip = excluded.ip,
            port = excluded.port,
            edition = excluded.edition,
            version_name = excluded.version_name,
            motd_clean = excluded.motd_clean,
            motd_html = excluded.motd_html,
            favicon = excluded.favicon,
            max_players = excluded.max_players,
            last_seen_at = datetime('now'),
            last_online_at = datetime('now'),
            views = views + 1",
    )
    .bind(&address)
    .bind(&resp.address.hostname)
    .bind(&resp.address.ip)
    .bind(resp.address.port as i64)
    .bind(&resp.edition)
    .bind(version_name)
    .bind(motd_clean)
    .bind(motd_html)
    .bind(&resp.favicon)
    .bind(max_players)
    .execute(db)
    .await;

    if upsert_result.is_err() {
        tracing::warn!(
            "failed to persist server {address}: {:?}",
            upsert_result.err()
        );
        return None;
    }

    let row = sqlx::query_as::<_, (i64, i64, String, String)>(
        "SELECT views, likes, first_seen_at, last_seen_at FROM servers WHERE address = ?",
    )
    .bind(&address)
    .fetch_optional(db)
    .await
    .ok()
    .flatten()?;

    Some(Popularity {
        views: row.0,
        likes: row.1,
        first_seen_at: row.2,
        last_seen_at: row.3,
    })
}

#[cfg(test)]
mod tests {
    use super::ampersand_codes;

    #[test]
    fn ampersand_becomes_a_code_only_before_a_code_letter() {
        assert_eq!(ampersand_codes("&6Or & &lgras"), "§6Or & §lgras");
        assert_eq!(ampersand_codes("Tom&Jerry&"), "Tom&Jerry&");
    }
}
