use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use mc_skin::RenderOptions;

use crate::error::ApiError;
use crate::state::SharedState;

#[derive(Deserialize)]
pub struct RenderQuery {
    /// "face", "head", or "full" (default: "full")
    #[serde(default = "default_render_type")]
    pub r#type: String,
    /// Pixel size (8-512, default: 128)
    #[serde(default = "default_size")]
    pub size: u32,
    /// Include overlay layer (default: true)
    #[serde(default = "default_overlay")]
    pub overlay: bool,
}

fn default_render_type() -> String {
    "full".to_string()
}
fn default_size() -> u32 {
    128
}
fn default_overlay() -> bool {
    true
}

/// Type de rendu 2D. Toute valeur inconnue donne le corps entier, comme avant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RenderKind {
    Face,
    Head,
    Full,
}

impl RenderKind {
    fn parse(raw: &str) -> Self {
        match raw {
            "face" => Self::Face,
            "head" => Self::Head,
            _ => Self::Full,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Face => "face",
            Self::Head => "head",
            Self::Full => "full",
        }
    }
}

/// Clé du cache des rendus 2D : chaque paramètre qui change l'image en fait partie,
/// sinon `?overlay=false` ou une autre taille recevrait l'image d'une autre requête.
fn render_cache_key(identifier: &str, kind: RenderKind, size: u32, overlay: bool) -> String {
    format!(
        "{}_{}_{size}_{overlay}",
        identifier.trim().to_lowercase(),
        kind.as_str()
    )
}

fn png_response(png: Vec<u8>) -> Response {
    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public, max-age=300"),
        ],
        png,
    )
        .into_response()
}

pub async fn render_skin(
    State(state): State<SharedState>,
    Path(identifier): Path<String>,
    Query(query): Query<RenderQuery>,
) -> Result<Response, ApiError> {
    let size = query.size.clamp(8, 512);
    let kind = RenderKind::parse(&query.r#type);
    let cache_key = render_cache_key(&identifier, kind, size, query.overlay);

    if let Some(cached) = state.render2d_cache.get(&cache_key).await {
        return Ok(png_response((*cached).clone()));
    }

    // Get player profile to find skin URL
    let profile = state
        .mojang
        .get_player(&identifier)
        .await
        .map_err(|e| match e {
            mc_mojang::MojangError::PlayerNotFound(_) => {
                ApiError::InvalidAddress(format!("player not found: {identifier}"))
            }
            mc_mojang::MojangError::InvalidUsername(msg) => ApiError::InvalidAddress(msg),
            other => ApiError::Internal(other.to_string()),
        })?;

    let skin_url = profile
        .skin
        .as_ref()
        .map(|s| s.url.as_str())
        .ok_or_else(|| ApiError::Internal("player has no skin".into()))?;

    // Fetch skin image
    let skin_img = mc_skin::fetch_skin(&state.http, skin_url)
        .await
        .map_err(|e| ApiError::Internal(format!("failed to fetch skin: {e}")))?;

    let opts = RenderOptions {
        size,
        overlay: query.overlay,
    };

    // Render based on type
    let rendered = match kind {
        RenderKind::Face => mc_skin::render_face(&skin_img, &opts),
        RenderKind::Head => mc_skin::render_head(&skin_img, &opts),
        RenderKind::Full => mc_skin::render_full_body(&skin_img, &opts),
    }
    .map_err(|e| ApiError::Internal(format!("render failed: {e}")))?;

    // Encode as PNG
    let mut png_bytes = std::io::Cursor::new(Vec::new());
    rendered
        .write_to(&mut png_bytes, image::ImageFormat::Png)
        .map_err(|e| ApiError::Internal(format!("PNG encode failed: {e}")))?;

    let png = png_bytes.into_inner();
    state.render2d_cache.insert(cache_key, png.clone()).await;

    Ok(png_response(png))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_key_depends_on_every_render_parameter() {
        let base = render_cache_key("Notch", RenderKind::Head, 128, true);
        assert_ne!(
            base,
            render_cache_key("Notch", RenderKind::Head, 128, false)
        );
        assert_ne!(base, render_cache_key("Notch", RenderKind::Face, 128, true));
        assert_ne!(base, render_cache_key("Notch", RenderKind::Full, 128, true));
        assert_ne!(base, render_cache_key("Notch", RenderKind::Head, 64, true));
        assert_ne!(base, render_cache_key("jeb_", RenderKind::Head, 128, true));
    }

    #[test]
    fn cache_key_ignores_identifier_case_and_spaces() {
        assert_eq!(
            render_cache_key(" NOTCH ", RenderKind::Face, 64, true),
            render_cache_key("notch", RenderKind::Face, 64, true)
        );
    }

    #[test]
    fn unknown_render_type_means_full_body() {
        assert_eq!(RenderKind::parse("face"), RenderKind::Face);
        assert_eq!(RenderKind::parse("head"), RenderKind::Head);
        assert_eq!(RenderKind::parse("full"), RenderKind::Full);
        assert_eq!(RenderKind::parse("bust"), RenderKind::Full);
    }
}
