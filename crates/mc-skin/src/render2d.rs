use image::{RgbaImage, imageops};

use crate::Result;
use crate::normalize::normalize_skin;

pub struct RenderOptions {
    pub size: u32,
    pub overlay: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            size: 128,
            overlay: true,
        }
    }
}

/// Render the front face of the head (8x8 pixels from the skin, scaled up).
pub fn render_face(skin: &RgbaImage, opts: &RenderOptions) -> Result<RgbaImage> {
    // Format 64×64 et règles d'opacité du jeu : sans ça, le chapeau opaque d'une skin
    // ancienne (Notch) recouvre tout le visage.
    let skin = &normalize_skin(skin)?;

    // Head front face: x=8, y=8, 8x8
    let mut face = crop_region(skin, 8, 8, 8, 8);

    // Overlay (hat layer) head front: x=40, y=8, 8x8
    if opts.overlay {
        let overlay = crop_region(skin, 40, 8, 8, 8);
        imageops::overlay(&mut face, &overlay, 0, 0);
    }

    Ok(scale_nearest(&face, opts.size, opts.size))
}

/// Render the head with all 6 visible faces in isometric-ish front view.
/// Returns a simple front view of the head for now.
pub fn render_head(skin: &RgbaImage, opts: &RenderOptions) -> Result<RgbaImage> {
    // For now, just render the face. Isometric rendering can be added later.
    render_face(skin, opts)
}

/// Render a full front view of the player body (flattened, not isometric).
/// Layout: head(8x8) on top of body(8x12), arms(4x12) on sides, legs(4x12) below.
/// Total base: 16x32 pixels.
pub fn render_full_body(skin: &RgbaImage, opts: &RenderOptions) -> Result<RgbaImage> {
    // Une skin 64×32 devient une 64×64 : bras et jambe gauches en miroir, couches
    // superposées transparentes, chapeau ignoré s'il est entièrement opaque.
    let skin = &normalize_skin(skin)?;

    // Base canvas: 16 wide, 32 tall
    let mut canvas = RgbaImage::new(16, 32);

    // --- Base layers ---

    // Head front: 8x8 at skin(8,8), place at canvas(4,0)
    let head = crop_region(skin, 8, 8, 8, 8);
    imageops::overlay(&mut canvas, &head, 4, 0);

    // Body front: 8x12 at skin(20,20), place at canvas(4,8)
    let body = crop_region(skin, 20, 20, 8, 12);
    imageops::overlay(&mut canvas, &body, 4, 8);

    // Right arm front: 4x12 at skin(44,20), place at canvas(0,8)
    let right_arm = crop_region(skin, 44, 20, 4, 12);
    imageops::overlay(&mut canvas, &right_arm, 0, 8);

    // Left arm front: 4x12 at skin(36,52), place at canvas(12,8)
    let left_arm = crop_region(skin, 36, 52, 4, 12);
    imageops::overlay(&mut canvas, &left_arm, 12, 8);

    // Right leg front: 4x12 at skin(4,20), place at canvas(4,20)
    let right_leg = crop_region(skin, 4, 20, 4, 12);
    imageops::overlay(&mut canvas, &right_leg, 4, 20);

    // Left leg front: 4x12 at skin(20,52), place at canvas(8,20)
    let left_leg = crop_region(skin, 20, 52, 4, 12);
    imageops::overlay(&mut canvas, &left_leg, 8, 20);

    // --- Overlay layers ---
    if opts.overlay {
        // Head overlay: skin(40,8)
        let head_ol = crop_region(skin, 40, 8, 8, 8);
        imageops::overlay(&mut canvas, &head_ol, 4, 0);

        // Body overlay: skin(20,36)
        let body_ol = crop_region(skin, 20, 36, 8, 12);
        imageops::overlay(&mut canvas, &body_ol, 4, 8);

        // Right arm overlay: skin(44,36)
        let ra_ol = crop_region(skin, 44, 36, 4, 12);
        imageops::overlay(&mut canvas, &ra_ol, 0, 8);

        // Left arm overlay: skin(52,52)
        let la_ol = crop_region(skin, 52, 52, 4, 12);
        imageops::overlay(&mut canvas, &la_ol, 12, 8);

        // Right leg overlay: skin(4,36)
        let rl_ol = crop_region(skin, 4, 36, 4, 12);
        imageops::overlay(&mut canvas, &rl_ol, 4, 20);

        // Left leg overlay: skin(4,52)
        let ll_ol = crop_region(skin, 4, 52, 4, 12);
        imageops::overlay(&mut canvas, &ll_ol, 8, 20);
    }

    // Scale to target size, maintaining 1:2 aspect ratio
    let width = opts.size;
    let height = opts.size * 2;
    Ok(scale_nearest(&canvas, width, height))
}

fn crop_region(img: &RgbaImage, x: u32, y: u32, w: u32, h: u32) -> RgbaImage {
    imageops::crop_imm(img, x, y, w, h).to_image()
}

fn scale_nearest(img: &RgbaImage, width: u32, height: u32) -> RgbaImage {
    imageops::resize(img, width, height, imageops::FilterType::Nearest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn dummy_skin() -> RgbaImage {
        RgbaImage::from_pixel(64, 64, Rgba([255, 0, 0, 255]))
    }

    #[test]
    fn test_render_face_dimensions() {
        let skin = dummy_skin();
        let opts = RenderOptions {
            size: 8,
            overlay: true,
        };
        let result = render_face(&skin, &opts).unwrap();
        assert_eq!(result.dimensions(), (8, 8));
    }

    #[test]
    fn test_render_face_default_size() {
        let skin = dummy_skin();
        let opts = RenderOptions::default();
        let result = render_face(&skin, &opts).unwrap();
        assert_eq!(result.dimensions(), (128, 128));
    }

    #[test]
    fn test_render_head_dimensions() {
        let skin = dummy_skin();
        let opts = RenderOptions {
            size: 64,
            overlay: true,
        };
        let result = render_head(&skin, &opts).unwrap();
        assert_eq!(result.dimensions(), (64, 64));
    }

    #[test]
    fn test_render_full_body_dimensions() {
        let skin = dummy_skin();
        let opts = RenderOptions {
            size: 16,
            overlay: true,
        };
        let result = render_full_body(&skin, &opts).unwrap();
        // width = size, height = size * 2
        assert_eq!(result.dimensions(), (16, 32));
    }

    #[test]
    fn test_render_face_with_overlay() {
        let skin = dummy_skin();
        let opts = RenderOptions {
            size: 32,
            overlay: true,
        };
        let result = render_face(&skin, &opts);
        assert!(result.is_ok());
    }

    /// Skin 64×32 dont la zone du chapeau est entièrement opaque, comme celle de Notch.
    fn opaque_legacy_skin() -> RgbaImage {
        let mut img = RgbaImage::from_pixel(64, 32, Rgba([200, 150, 120, 255]));
        for y in 0..16 {
            for x in 32..64 {
                img.put_pixel(x, y, Rgba([0, 0, 0, 255]));
            }
        }
        img
    }

    #[test]
    fn test_legacy_opaque_hat_does_not_hide_face() {
        let opts = RenderOptions {
            size: 8,
            overlay: true,
        };
        let face = render_face(&opaque_legacy_skin(), &opts).unwrap();
        for p in face.pixels() {
            assert_eq!(*p, Rgba([200, 150, 120, 255]));
        }
        let head = render_head(&opaque_legacy_skin(), &opts).unwrap();
        assert_eq!(*head.get_pixel(4, 4), Rgba([200, 150, 120, 255]));
    }

    #[test]
    fn test_legacy_full_body_head_is_not_black() {
        let opts = RenderOptions {
            size: 16,
            overlay: true,
        };
        let body = render_full_body(&opaque_legacy_skin(), &opts).unwrap();
        // Tête en (4..12, 0..8), bras gauche en (12..16, 8..20), jambe gauche en (8..12, 20..32).
        assert_eq!(*body.get_pixel(8, 4), Rgba([200, 150, 120, 255]));
        assert_eq!(body.get_pixel(13, 10).0[3], 255);
        assert_eq!(body.get_pixel(9, 25).0[3], 255);
    }

    #[test]
    fn test_legacy_hat_with_transparency_is_drawn_on_full_body() {
        let mut skin = opaque_legacy_skin();
        skin.put_pixel(32, 0, Rgba([0, 0, 0, 0]));
        let opts = RenderOptions {
            size: 16,
            overlay: true,
        };
        let body = render_full_body(&skin, &opts).unwrap();
        assert_eq!(*body.get_pixel(8, 4), Rgba([0, 0, 0, 255]));
    }

    #[test]
    fn test_overlay_false_skips_hat() {
        let mut skin = dummy_skin();
        for y in 8..16 {
            for x in 40..48 {
                skin.put_pixel(x, y, Rgba([0, 255, 0, 255]));
            }
        }
        let with = render_face(
            &skin,
            &RenderOptions {
                size: 8,
                overlay: true,
            },
        )
        .unwrap();
        let without = render_face(
            &skin,
            &RenderOptions {
                size: 8,
                overlay: false,
            },
        )
        .unwrap();
        assert_eq!(*with.get_pixel(0, 0), Rgba([0, 255, 0, 255]));
        assert_eq!(*without.get_pixel(0, 0), Rgba([255, 0, 0, 255]));
    }

    #[test]
    fn test_render_face_without_overlay() {
        let skin = dummy_skin();
        let opts = RenderOptions {
            size: 32,
            overlay: false,
        };
        let result = render_face(&skin, &opts);
        assert!(result.is_ok());
    }
}
