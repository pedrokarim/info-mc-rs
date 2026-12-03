//! Visites arrivées avec un paramètre `?ref=` (par exemple `ref=ascencia-discord`).
//!
//! Le serveur web SvelteKit signale chaque page ouverte avec `ref` à la route interne
//! `POST /api/v1/internal/ref-visit` ; le proxy public de SvelteKit refuse ce chemin, et
//! l'API n'est pas exposée hors du réseau Docker. Le back-office lit les totaux par
//! `GET /api/v1/admin/analytics/referrals`.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Extension, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::error::ApiError;
use crate::middleware::admin_auth::AdminClaims;
use crate::routes::admin::analytics::AnalyticsQuery;
use crate::state::AppState;

const MAX_REF_LENGTH: usize = 64;

/// Garde une provenance lisible : minuscules, chiffres, `-`, `_` et `.`, 64 caractères au plus.
/// Tout le reste est refusé pour que n'importe qui ne remplisse pas la table de bruit.
pub fn normalize_ref(raw: &str) -> Option<String> {
    let value = raw.trim().to_lowercase();
    let valid = !value.is_empty()
        && value.len() <= MAX_REF_LENGTH
        && value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_' | '.'));
    valid.then_some(value)
}

/// Ajoute une visite au compteur du jour pour cette provenance.
pub async fn record_visit(db: &SqlitePool, source: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO referral_visits (ref, day, visits) VALUES (?, date('now'), 1)
         ON CONFLICT(ref, day) DO UPDATE SET visits = visits + 1",
    )
    .bind(source)
    .execute(db)
    .await?;
    Ok(())
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ReferralTotal {
    #[serde(rename = "ref")]
    pub source: String,
    pub visits: i64,
    pub last_day: String,
}

/// Totaux par provenance sur les `days` derniers jours, du plus visité au moins visité.
pub async fn referral_totals(
    db: &SqlitePool,
    days: i64,
) -> Result<Vec<ReferralTotal>, sqlx::Error> {
    sqlx::query_as(
        "SELECT ref AS source, SUM(visits) AS visits, MAX(day) AS last_day
         FROM referral_visits
         WHERE day > date('now', ?)
         GROUP BY ref
         ORDER BY visits DESC, ref ASC",
    )
    .bind(format!("-{days} days"))
    .fetch_all(db)
    .await
}

#[derive(Deserialize)]
pub struct RefVisitBody {
    #[serde(rename = "ref")]
    pub source: String,
}

/// POST /api/v1/internal/ref-visit (appelée par le serveur web, jamais par le navigateur)
pub async fn record_ref_visit(
    State(state): State<Arc<AppState>>,
    Json(body): Json<RefVisitBody>,
) -> Result<StatusCode, ApiError> {
    let Some(source) = normalize_ref(&body.source) else {
        return Ok(StatusCode::BAD_REQUEST);
    };
    record_visit(&state.db, &source)
        .await
        .map_err(|e| ApiError::InternalError(e.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}

/// GET /api/v1/admin/analytics/referrals?days=30 (protected)
pub async fn admin_referrals(
    State(state): State<Arc<AppState>>,
    Extension(_claims): Extension<AdminClaims>,
    Query(query): Query<AnalyticsQuery>,
) -> Result<Json<Vec<ReferralTotal>>, ApiError> {
    let days = query.days.clamp(1, 365);
    let rows = referral_totals(&state.db, days)
        .await
        .map_err(|e| ApiError::InternalError(e.to_string()))?;
    Ok(Json(rows))
}

/// Crée la table des visites. Appelée au démarrage, sans effet si elle existe.
pub async fn create_table(db: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS referral_visits (
            ref TEXT NOT NULL,
            day TEXT NOT NULL,
            visits INTEGER NOT NULL DEFAULT 0,
            PRIMARY KEY (ref, day)
        )",
    )
    .execute(db)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn db() -> SqlitePool {
        let db = SqlitePool::connect("sqlite::memory:").await.unwrap();
        create_table(&db).await.unwrap();
        db
    }

    #[test]
    fn normalize_ref_accepts_slugs_only() {
        assert_eq!(
            normalize_ref(" Ascencia-Discord "),
            Some("ascencia-discord".to_string())
        );
        assert_eq!(normalize_ref("top.gg_v2"), Some("top.gg_v2".to_string()));
        assert_eq!(normalize_ref(""), None);
        assert_eq!(normalize_ref("a b"), None);
        assert_eq!(normalize_ref("<script>"), None);
        assert_eq!(normalize_ref("é"), None);
        assert_eq!(normalize_ref(&"a".repeat(65)), None);
    }

    #[tokio::test]
    async fn visits_are_counted_per_ref() {
        let db = db().await;
        record_visit(&db, "ascencia-discord").await.unwrap();
        record_visit(&db, "ascencia-discord").await.unwrap();
        record_visit(&db, "reddit").await.unwrap();

        let totals = referral_totals(&db, 30).await.unwrap();
        assert_eq!(totals.len(), 2);
        assert_eq!(totals[0].source, "ascencia-discord");
        assert_eq!(totals[0].visits, 2);
        assert_eq!(totals[1].source, "reddit");
        assert_eq!(totals[1].visits, 1);
    }

    #[tokio::test]
    async fn old_days_are_left_out() {
        let db = db().await;
        sqlx::query(
            "INSERT INTO referral_visits (ref, day, visits) VALUES ('old', date('now', '-40 days'), 9)",
        )
        .execute(&db)
        .await
        .unwrap();
        record_visit(&db, "new").await.unwrap();

        let totals = referral_totals(&db, 30).await.unwrap();
        assert_eq!(totals.len(), 1);
        assert_eq!(totals[0].source, "new");
    }
}
