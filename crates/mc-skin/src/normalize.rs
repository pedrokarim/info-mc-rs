//! Mise au format du jeu d'une skin téléchargée.
//!
//! Reprend ce que fait le client Minecraft à la réception d'une skin
//! (`SkinTextureDownloader.processLegacySkin`) :
//! - une skin ancienne en 64×32 est recopiée dans une image 64×64, et le bras et la jambe
//!   gauches, absents de l'ancien format, sont les miroirs des droits ;
//! - sur une skin 64×32, la zone du chapeau est ignorée si elle n'a aucun pixel transparent
//!   (« Notch transparency hack ») : les anciennes skins, celle de Notch comprise, y ont
//!   souvent un aplat opaque qui recouvrirait tout le visage ;
//! - les zones de la couche de base sont rendues opaques.
//!
//! Après ce passage, les rendus 2D et 3D ne connaissent plus que la disposition 64×64.

use image::{Rgba, RgbaImage};

use crate::{Result, SkinError};

/// Vérifie qu'une image a les dimensions d'une skin : 64×64, ou 64×32 pour l'ancien format.
pub fn validate_skin(skin: &RgbaImage) -> Result<()> {
    let (w, h) = skin.dimensions();
    if w != 64 || (h != 64 && h != 32) {
        return Err(SkinError::InvalidImage(format!(
            "expected 64x64 or 64x32, got {w}x{h}"
        )));
    }
    Ok(())
}

/// Renvoie la skin au format 64×64, avec les règles d'opacité du jeu appliquées.
pub fn normalize_skin(skin: &RgbaImage) -> Result<RgbaImage> {
    validate_skin(skin)?;
    let legacy = skin.height() == 32;

    let mut out = if legacy {
        let mut img = RgbaImage::from_pixel(64, 64, Rgba([0, 0, 0, 0]));
        for (x, y, p) in skin.enumerate_pixels() {
            img.put_pixel(x, y, *p);
        }
        // Jambe gauche, recopiée en miroir depuis la jambe droite.
        copy_rect_mirrored(&mut img, 4, 16, 16, 32, 4, 4);
        copy_rect_mirrored(&mut img, 8, 16, 16, 32, 4, 4);
        copy_rect_mirrored(&mut img, 0, 20, 24, 32, 4, 12);
        copy_rect_mirrored(&mut img, 4, 20, 16, 32, 4, 12);
        copy_rect_mirrored(&mut img, 8, 20, 8, 32, 4, 12);
        copy_rect_mirrored(&mut img, 12, 20, 16, 32, 4, 12);
        // Bras gauche, recopié en miroir depuis le bras droit.
        copy_rect_mirrored(&mut img, 44, 16, -8, 32, 4, 4);
        copy_rect_mirrored(&mut img, 48, 16, -8, 32, 4, 4);
        copy_rect_mirrored(&mut img, 40, 20, 0, 32, 4, 12);
        copy_rect_mirrored(&mut img, 44, 20, -8, 32, 4, 12);
        copy_rect_mirrored(&mut img, 48, 20, -16, 32, 4, 12);
        copy_rect_mirrored(&mut img, 52, 20, -8, 32, 4, 12);
        img
    } else {
        skin.clone()
    };

    // Tête, couche de base.
    set_no_alpha(&mut out, 0, 0, 32, 16);
    if legacy {
        hide_opaque_hat(&mut out);
    }
    // Corps, bras et jambe droits, couche de base.
    set_no_alpha(&mut out, 0, 16, 64, 32);
    // Jambe et bras gauches, couche de base.
    set_no_alpha(&mut out, 16, 48, 48, 64);

    Ok(out)
}

/// Rend transparente la zone du chapeau (x 32..64, y 0..16) si elle n'a aucun pixel
/// transparent. Le jeu considère qu'un alpha sous 128 est transparent.
fn hide_opaque_hat(img: &mut RgbaImage) {
    let has_transparency = (0..16).any(|y| (32..64).any(|x| img.get_pixel(x, y).0[3] < 128));
    if has_transparency {
        return;
    }
    for y in 0..16 {
        for x in 32..64 {
            img.get_pixel_mut(x, y).0[3] = 0;
        }
    }
}

fn set_no_alpha(img: &mut RgbaImage, x0: u32, y0: u32, x1: u32, y1: u32) {
    for y in y0..y1 {
        for x in x0..x1 {
            img.get_pixel_mut(x, y).0[3] = 255;
        }
    }
}

/// Copie le rectangle (`x`, `y`, `w`, `h`) décalé de (`dx`, `dy`), retourné à l'horizontale,
/// comme `copyRect(..., true, false)` dans le client.
fn copy_rect_mirrored(img: &mut RgbaImage, x: u32, y: u32, dx: i32, dy: i32, w: u32, h: u32) {
    for row in 0..h {
        for col in 0..w {
            let src = *img.get_pixel(x + col, y + row);
            let dest_x = (x as i32 + dx) as u32 + (w - 1 - col);
            let dest_y = (y as i32 + dy) as u32 + row;
            img.put_pixel(dest_x, dest_y, src);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SKIN: Rgba<u8> = Rgba([200, 150, 120, 255]);
    const HAT: Rgba<u8> = Rgba([0, 0, 0, 255]);

    /// Skin ancienne comme celle de Notch : tout est opaque, chapeau compris.
    fn opaque_legacy_skin() -> RgbaImage {
        let mut img = RgbaImage::from_pixel(64, 32, SKIN);
        for y in 0..16 {
            for x in 32..64 {
                img.put_pixel(x, y, HAT);
            }
        }
        img
    }

    #[test]
    fn rejects_wrong_dimensions() {
        assert!(normalize_skin(&RgbaImage::new(32, 32)).is_err());
        assert!(normalize_skin(&RgbaImage::new(64, 48)).is_err());
    }

    #[test]
    fn legacy_skin_becomes_64x64() {
        let out = normalize_skin(&opaque_legacy_skin()).unwrap();
        assert_eq!(out.dimensions(), (64, 64));
    }

    #[test]
    fn opaque_legacy_hat_is_hidden() {
        let out = normalize_skin(&opaque_legacy_skin()).unwrap();
        for y in 0..16 {
            for x in 32..64 {
                assert_eq!(out.get_pixel(x, y).0[3], 0, "hat pixel ({x},{y})");
            }
        }
        // Le visage, lui, reste intact.
        assert_eq!(*out.get_pixel(12, 12), SKIN);
    }

    #[test]
    fn legacy_hat_with_transparency_is_kept() {
        let mut skin = opaque_legacy_skin();
        skin.put_pixel(33, 1, Rgba([0, 0, 0, 0]));
        let out = normalize_skin(&skin).unwrap();
        assert_eq!(*out.get_pixel(40, 8), HAT);
    }

    #[test]
    fn opaque_hat_of_modern_skin_is_kept() {
        let mut skin = RgbaImage::from_pixel(64, 64, SKIN);
        skin.put_pixel(40, 8, HAT);
        let out = normalize_skin(&skin).unwrap();
        assert_eq!(*out.get_pixel(40, 8), HAT);
    }

    #[test]
    fn legacy_left_limbs_mirror_right_limbs() {
        let mut skin = opaque_legacy_skin();
        // Jambe droite, face avant (4..8, 20..32) : colonne de gauche marquée.
        let mark = Rgba([255, 0, 0, 255]);
        for y in 20..32 {
            skin.put_pixel(4, y, mark);
        }
        // Bras droit, face avant (44..48, 20..32) : colonne de gauche marquée.
        let arm_mark = Rgba([0, 0, 255, 255]);
        for y in 20..32 {
            skin.put_pixel(44, y, arm_mark);
        }
        let out = normalize_skin(&skin).unwrap();
        // Jambe gauche, face avant (20..24, 52..64) : la marque passe à droite.
        assert_eq!(*out.get_pixel(23, 52), mark);
        assert_eq!(*out.get_pixel(20, 52), SKIN);
        // Bras gauche, face avant (36..40, 52..64).
        assert_eq!(*out.get_pixel(39, 52), arm_mark);
        assert_eq!(*out.get_pixel(36, 52), SKIN);
    }

    #[test]
    fn legacy_overlay_layers_are_transparent() {
        let out = normalize_skin(&opaque_legacy_skin()).unwrap();
        // Veste (20, 36), manche gauche (52, 52), jambière gauche (4, 52).
        assert_eq!(out.get_pixel(20, 36).0[3], 0);
        assert_eq!(out.get_pixel(52, 52).0[3], 0);
        assert_eq!(out.get_pixel(4, 52).0[3], 0);
    }

    #[test]
    fn base_layer_is_made_opaque() {
        let mut skin = RgbaImage::from_pixel(64, 64, Rgba([10, 20, 30, 0]));
        skin.put_pixel(9, 9, Rgba([10, 20, 30, 40]));
        let out = normalize_skin(&skin).unwrap();
        assert_eq!(out.get_pixel(9, 9).0[3], 255);
        assert_eq!(out.get_pixel(20, 20).0[3], 255);
        assert_eq!(out.get_pixel(36, 52).0[3], 255);
        // La couche du chapeau garde sa transparence.
        assert_eq!(out.get_pixel(40, 8).0[3], 0);
    }
}
