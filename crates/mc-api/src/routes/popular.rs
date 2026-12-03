use axum::Json;
use axum::extract::{Query, State};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::error::ApiError;
use crate::state::SharedState;

/// Popularity stats attached to player/server responses.
#[derive(Debug, Clone, Serialize)]
pub struct Popularity {
    pub views: i64,
    pub likes: i64,
    pub first_seen_at: String,
    pub last_seen_at: String,
}

// -- Popular/Recent player entries --

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PopularPlayerEntry {
    pub uuid: String,
    pub username: String,
    pub skin_url: Option<String>,
    pub skin_model: Option<String>,
    pub views: i64,
    pub likes: i64,
    pub first_seen_at: String,
    pub last_seen_at: String,
}

// -- Popular/Recent server entries --

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PopularServerEntry {
    pub address: String,
    pub hostname: String,
    pub port: i64,
    pub edition: String,
    pub version_name: Option<String>,
    pub motd_clean: Option<String>,
    pub motd_html: Option<String>,
    pub favicon: Option<String>,
    pub max_players: Option<i64>,
    pub views: i64,
    pub likes: i64,
    pub first_seen_at: String,
    pub last_seen_at: String,
    pub last_online_at: Option<String>,
}

/// Colonnes lues pour `PopularServerEntry`, partagées par les listes populaires et récentes.
/// Une colonne oubliée dans une seule requête (motd_html) faisait répondre 500 à
/// `/recent/servers` : sqlx refuse de construire la ligne.
const SERVER_ENTRY_SELECT: &str = "SELECT address, hostname, port, edition, version_name, motd_clean, motd_html, favicon, max_players,
        views, likes, first_seen_at, last_seen_at, last_online_at
 FROM servers WHERE status = 'active'";

/// Colonnes de `PopularPlayerEntry`. Un pseudo repris par un autre compte reste en base sous
/// l'ancien UUID : seule la ligne vue le plus récemment le garde, sinon le pseudo paraissait
/// deux fois dans les classements et le sitemap.
const PLAYER_ENTRY_SELECT: &str =
    "SELECT uuid, username, skin_url, skin_model, views, likes, first_seen_at, last_seen_at
 FROM players WHERE status = 'active'
   AND NOT EXISTS (SELECT 1 FROM players newer WHERE newer.status = 'active'
     AND lower(newer.username) = lower(players.username)
     AND newer.last_seen_at > players.last_seen_at)";

/// `order` vient d'une liste fixe du code, jamais de la requête.
async fn fetch_player_entries(
    db: &sqlx::SqlitePool,
    order: &str,
    limit: i64,
    offset: i64,
) -> Result<Vec<PopularPlayerEntry>, sqlx::Error> {
    let sql = format!("{PLAYER_ENTRY_SELECT} ORDER BY {order} LIMIT ? OFFSET ?");
    sqlx::query_as(&sql)
        .bind(limit)
        .bind(offset)
        .fetch_all(db)
        .await
}

// -- Query params --

#[derive(Deserialize)]
pub struct PopularQuery {
    #[serde(default = "default_sort")]
    pub sort: String,
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_sort() -> String {
    "views".to_string()
}

fn default_limit() -> i64 {
    20
}

#[derive(Deserialize)]
pub struct RecentQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn clamp_limit(limit: i64) -> i64 {
    limit.clamp(1, 100)
}

fn clamp_offset(offset: i64) -> i64 {
    offset.max(0)
}

// -- Handlers --

/// GET /api/v1/popular/players?sort=views|likes&limit=20&offset=0
pub async fn popular_players(
    State(state): State<SharedState>,
    Query(query): Query<PopularQuery>,
) -> Result<Json<Vec<PopularPlayerEntry>>, ApiError> {
    let order_col = match query.sort.as_str() {
        "likes" => "likes",
        _ => "views",
    };
    let limit = clamp_limit(query.limit);
    let offset = clamp_offset(query.offset);

    let order = if order_col == "likes" {
        "likes DESC, views DESC"
    } else {
        "views DESC, likes DESC"
    };
    let rows = fetch_player_entries(&state.db, order, limit, offset)
        .await
        .map_err(|e| ApiError::InternalError(e.to_string()))?;

    Ok(Json(rows))
}

/// GET /api/v1/popular/servers?sort=views|likes&limit=20&offset=0
pub async fn popular_servers(
    State(state): State<SharedState>,
    Query(query): Query<PopularQuery>,
) -> Result<Json<Vec<PopularServerEntry>>, ApiError> {
    let order_col = match query.sort.as_str() {
        "likes" => "likes",
        _ => "views",
    };
    let limit = clamp_limit(query.limit);
    let offset = clamp_offset(query.offset);

    let order = if order_col == "likes" {
        "likes DESC, views DESC"
    } else {
        "views DESC, likes DESC"
    };
    let rows = fetch_server_entries(&state.db, order, limit, offset)
        .await
        .map_err(|e| ApiError::InternalError(e.to_string()))?;

    Ok(Json(rows))
}

/// GET /api/v1/recent/players?limit=20&offset=0
pub async fn recent_players(
    State(state): State<SharedState>,
    Query(query): Query<RecentQuery>,
) -> Result<Json<Vec<PopularPlayerEntry>>, ApiError> {
    let limit = clamp_limit(query.limit);
    let offset = clamp_offset(query.offset);

    let rows = fetch_player_entries(&state.db, "last_seen_at DESC", limit, offset)
        .await
        .map_err(|e| ApiError::InternalError(e.to_string()))?;

    Ok(Json(rows))
}

/// GET /api/v1/recent/servers?limit=20&offset=0
pub async fn recent_servers(
    State(state): State<SharedState>,
    Query(query): Query<RecentQuery>,
) -> Result<Json<Vec<PopularServerEntry>>, ApiError> {
    let limit = clamp_limit(query.limit);
    let offset = clamp_offset(query.offset);

    let rows = fetch_server_entries(&state.db, "last_seen_at DESC", limit, offset)
        .await
        .map_err(|e| ApiError::InternalError(e.to_string()))?;

    Ok(Json(rows))
}

/// Lit une page de serveurs actifs. `order` vient toujours d'une constante du code,
/// jamais de la requête du client.
async fn fetch_server_entries(
    db: &SqlitePool,
    order: &'static str,
    limit: i64,
    offset: i64,
) -> Result<Vec<PopularServerEntry>, sqlx::Error> {
    let sql = format!("{SERVER_ENTRY_SELECT} ORDER BY {order} LIMIT ? OFFSET ?");
    sqlx::query_as(&sql)
        .bind(limit)
        .bind(offset)
        .fetch_all(db)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Base en mémoire avec la table `servers` telle que la crée `AppState::new`,
    /// migration `motd_html` comprise.
    async fn db_with_servers() -> SqlitePool {
        let db = SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::query(
            "CREATE TABLE servers (
                address TEXT PRIMARY KEY,
                hostname TEXT NOT NULL,
                ip TEXT NOT NULL,
                port INTEGER NOT NULL,
                edition TEXT NOT NULL,
                version_name TEXT,
                motd_clean TEXT,
                favicon TEXT,
                max_players INTEGER,
                status TEXT NOT NULL DEFAULT 'active',
                first_seen_at TEXT NOT NULL DEFAULT (datetime('now')),
                last_seen_at TEXT NOT NULL DEFAULT (datetime('now')),
                last_online_at TEXT,
                views INTEGER NOT NULL DEFAULT 1,
                likes INTEGER NOT NULL DEFAULT 0
            )",
        )
        .execute(&db)
        .await
        .unwrap();
        sqlx::query("ALTER TABLE servers ADD COLUMN motd_html TEXT")
            .execute(&db)
            .await
            .unwrap();
        for (address, seen, views) in [
            ("old.example.net", "2026-01-01 00:00:00", 50),
            ("new.example.net", "2026-12-01 00:00:00", 5),
        ] {
            sqlx::query(
                "INSERT INTO servers (address, hostname, ip, port, edition, motd_html, last_seen_at, views)
                 VALUES (?, ?, '127.0.0.1', 25565, 'java', '<span>MOTD</span>', ?, ?)",
            )
            .bind(address)
            .bind(address)
            .bind(seen)
            .bind(views)
            .execute(&db)
            .await
            .unwrap();
        }
        db
    }

    #[tokio::test]
    async fn recent_servers_query_builds_entries() {
        let db = db_with_servers().await;
        let rows = fetch_server_entries(&db, "last_seen_at DESC", 20, 0)
            .await
            .unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].address, "new.example.net");
        assert_eq!(rows[0].motd_html.as_deref(), Some("<span>MOTD</span>"));
    }

    #[tokio::test]
    async fn popular_servers_query_orders_by_views() {
        let db = db_with_servers().await;
        let rows = fetch_server_entries(&db, "views DESC, likes DESC", 1, 0)
            .await
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].address, "old.example.net");
    }

    #[tokio::test]
    async fn a_reused_username_is_listed_once_for_its_latest_holder() {
        let db = SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::query(
            "CREATE TABLE players (
                uuid TEXT PRIMARY KEY,
                username TEXT NOT NULL,
                skin_url TEXT,
                skin_model TEXT,
                status TEXT NOT NULL DEFAULT 'active',
                first_seen_at TEXT NOT NULL DEFAULT (datetime('now')),
                last_seen_at TEXT NOT NULL DEFAULT (datetime('now')),
                views INTEGER NOT NULL DEFAULT 1,
                likes INTEGER NOT NULL DEFAULT 0
            )",
        )
        .execute(&db)
        .await
        .unwrap();
        for (uuid, name, seen, views) in [
            ("old", "Sumugi", "2026-03-25 12:00:00", 1),
            ("new", "sumugi", "2026-12-03 16:00:00", 62),
            ("other", "jeb_", "2026-06-01 00:00:00", 10),
        ] {
            sqlx::query(
                "INSERT INTO players (uuid, username, last_seen_at, views) VALUES (?, ?, ?, ?)",
            )
            .bind(uuid)
            .bind(name)
            .bind(seen)
            .bind(views)
            .execute(&db)
            .await
            .unwrap();
        }
        let rows = fetch_player_entries(&db, "views DESC", 20, 0)
            .await
            .unwrap();
        let uuids: Vec<&str> = rows.iter().map(|r| r.uuid.as_str()).collect();
        assert_eq!(uuids, ["new", "other"]);
    }
}
