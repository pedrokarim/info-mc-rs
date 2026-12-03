//! Rendu PNG d'un serveur tel qu'il apparaît dans la liste multijoueur de Minecraft :
//! icône, nom, MOTD sur deux lignes, nombre de joueurs et barres de latence.
//!
//! Les mesures sont celles de l'interface du jeu à l'échelle 1 (une ligne de texte fait
//! 9 pixels, l'icône 32), multipliées par `scale` à la sortie.

use std::collections::HashMap;

use ab_glyph::{Font, FontRef, PxScale, point};
use base64::Engine;
use image::{ImageFormat, Rgba, RgbaImage, imageops};
use mc_motd::{MotdNode, parse_motd};

static MINECRAFT_TTF: &[u8] = include_bytes!("../assets/minecraft.ttf");
static UNIFONT_OTF: &[u8] = include_bytes!("../assets/unifont.otf");

const PAD: i32 = 2;
const ICON: i32 = 32;
const TEXT_X: i32 = PAD + ICON + 3;
/// Largeur de coupe du MOTD dans le jeu.
const MOTD_WIDTH: i32 = 271;
const WIDTH: i32 = TEXT_X + MOTD_WIDTH + PAD;
const HEIGHT: i32 = ICON + 2 * PAD;
/// Ligne de base du texte, depuis le haut de la ligne.
const BASELINE: i32 = 7;
/// Hauteur d'une ligne de texte.
const LINE: i32 = 9;
const PING_W: i32 = 10;

const BACKGROUND: u32 = 0x121212;
const NAME_COLOR: u32 = 0xFFFFFF;
/// Couleur par défaut du MOTD dans la liste des serveurs.
const MOTD_COLOR: u32 = 0x808080;
const GRAY: u32 = 0xAAAAAA;
const DARK_GRAY: u32 = 0x555555;
const DARK_RED: u32 = 0xAA0000;

/// Ce que montre une ligne de la liste des serveurs.
pub struct ServerCard<'a> {
    /// Nom affiché en blanc sur la première ligne (l'adresse, en pratique).
    pub name: &'a str,
    /// MOTD tel que reçu : chaîne à codes `§` ou composant JSON.
    pub motd: Option<&'a serde_json::Value>,
    /// Icône en URL `data:image/png;base64,…`.
    pub favicon: Option<&'a str>,
    pub players: Option<(i32, i32)>,
    pub latency_ms: Option<u64>,
    pub online: bool,
}

/// Plus petite et plus grande échelle acceptées.
pub const SCALES: std::ops::RangeInclusive<u32> = 1..=4;

/// Rendu encodé en PNG.
pub fn render_png(card: &ServerCard, scale: u32) -> Vec<u8> {
    let img = render(card, scale);
    let mut png = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png)
        .expect("encodage PNG en mémoire");
    png
}

pub fn render(card: &ServerCard, scale: u32) -> RgbaImage {
    let s = scale.clamp(*SCALES.start(), *SCALES.end()) as i32;
    let mut c = Canvas::new(s);
    c.fill(0, 0, WIDTH, HEIGHT, BACKGROUND);
    c.draw_icon(card.favicon);

    // Joueurs et latence, à droite de la première ligne.
    let ping_x = WIDTH - PAD - PING_W;
    c.draw_ping(
        ping_x,
        PAD,
        if card.online { card.latency_ms } else { None },
    );
    let right_text: Vec<Styled> = match (card.online, card.players) {
        (true, Some((online, max))) => {
            let mut t = styled(&online.to_string(), GRAY);
            t.extend(styled("/", DARK_GRAY));
            t.extend(styled(&max.to_string(), GRAY));
            t
        }
        (true, None) => Vec::new(),
        (false, _) => styled("Hors ligne", DARK_RED),
    };
    let right_w = c.width(&right_text);
    let right_x = ping_x - 5 - right_w;
    c.draw_line(right_x, PAD + 1, &right_text);

    // Nom, coupé avant le nombre de joueurs.
    let name_max = right_x - 4 - TEXT_X;
    let name = c.ellipsize(styled(card.name, NAME_COLOR), name_max);
    c.draw_line(TEXT_X, PAD + 1, &name);

    // MOTD : deux lignes au plus, coupées à la largeur du jeu.
    let motd: Vec<Styled> = if card.online {
        card.motd
            .map(|v| from_nodes(&parse_motd(v)))
            .unwrap_or_default()
    } else {
        styled("Connexion au serveur impossible", DARK_RED)
    };
    for (i, line) in c.wrap(&motd, MOTD_WIDTH).iter().take(2).enumerate() {
        c.draw_line(TEXT_X, PAD + 12 + i as i32 * LINE, line);
    }

    c.img
}

/// Un caractère et son style, couleur déjà résolue.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Styled {
    ch: char,
    color: u32,
    bold: bool,
    italic: bool,
    underlined: bool,
    strikethrough: bool,
    obfuscated: bool,
}

fn styled(text: &str, color: u32) -> Vec<Styled> {
    text.chars()
        .map(|ch| Styled {
            ch,
            color,
            bold: false,
            italic: false,
            underlined: false,
            strikethrough: false,
            obfuscated: false,
        })
        .collect()
}

fn from_nodes(nodes: &[MotdNode]) -> Vec<Styled> {
    let mut out = Vec::new();
    for node in nodes {
        let color = node
            .style
            .color
            .as_ref()
            .and_then(|c| u32::from_str_radix(c.to_css().trim_start_matches('#'), 16).ok())
            .unwrap_or(MOTD_COLOR);
        for ch in node.text.chars() {
            // Les retours chariot et tabulations n'ont pas de glyphe dans le jeu.
            if ch == '\r' {
                continue;
            }
            out.push(Styled {
                ch: if ch == '\t' { ' ' } else { ch },
                color,
                bold: node.style.bold,
                italic: node.style.italic,
                underlined: node.style.underlined,
                strikethrough: node.style.strikethrough,
                obfuscated: node.style.obfuscated,
            });
        }
    }
    out
}

/// Glyphe tramé à l'échelle de sortie, en pixels pleins (les polices sont des polices de
/// pixels : aucun lissage).
struct Glyph {
    /// Décalage du coin haut gauche depuis la plume et le haut de la ligne, en pixels de sortie.
    ox: i32,
    oy: i32,
    w: i32,
    h: i32,
    mask: Vec<bool>,
    /// Avance en pixels de l'interface.
    advance: i32,
}

struct Canvas {
    img: RgbaImage,
    s: i32,
    minecraft: FontRef<'static>,
    unifont: FontRef<'static>,
    glyphs: HashMap<char, Glyph>,
}

impl Canvas {
    fn new(s: i32) -> Self {
        Self {
            img: RgbaImage::new((WIDTH * s) as u32, (HEIGHT * s) as u32),
            s,
            minecraft: FontRef::try_from_slice(MINECRAFT_TTF).expect("police Minecraft"),
            unifont: FontRef::try_from_slice(UNIFONT_OTF).expect("police Unifont"),
            glyphs: HashMap::new(),
        }
    }

    fn put(&mut self, x: i32, y: i32, color: u32) {
        if x >= 0 && y >= 0 && (x as u32) < self.img.width() && (y as u32) < self.img.height() {
            let [_, r, g, b] = color.to_be_bytes();
            self.img.put_pixel(x as u32, y as u32, Rgba([r, g, b, 255]));
        }
    }

    /// Rectangle plein, en pixels de l'interface.
    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let s = self.s;
        for py in y * s..(y + h) * s {
            for px in x * s..(x + w) * s {
                self.put(px, py, color);
            }
        }
    }

    fn draw_icon(&mut self, favicon: Option<&str>) {
        let size = (ICON * self.s) as u32;
        let icon = favicon
            .and_then(|f| f.split_once("base64,").map(|(_, b)| b))
            .and_then(|b| {
                base64::engine::general_purpose::STANDARD
                    .decode(b.trim())
                    .ok()
            })
            .and_then(|bytes| image::load_from_memory(&bytes).ok())
            .map(|i| imageops::resize(&i.to_rgba8(), size, size, imageops::FilterType::Nearest));
        match icon {
            Some(icon) => {
                let off = (PAD * self.s) as i64;
                imageops::overlay(&mut self.img, &icon, off, off);
            }
            None => {
                // Pas d'icône : un carré neutre, comme la place vide du jeu.
                self.fill(PAD, PAD, ICON, ICON, 0x2B2B2B);
                self.fill(PAD + 1, PAD + 1, ICON - 2, ICON - 2, 0x1C1C1C);
            }
        }
    }

    /// Barres de latence (10 × 8) : cinq barres, moins à mesure que la latence monte,
    /// aucune allumée quand le serveur ne répond pas.
    fn draw_ping(&mut self, x: i32, y: i32, latency: Option<u64>) {
        let lit = match latency {
            None => 0,
            Some(ms) if ms < 150 => 5,
            Some(ms) if ms < 300 => 4,
            Some(ms) if ms < 600 => 3,
            Some(ms) if ms < 1000 => 2,
            Some(_) => 1,
        };
        let color = if lit == 0 { DARK_RED } else { 0x55FF55 };
        for k in 0..5 {
            let h = 2 + k + k / 2;
            let bx = x + k * 2;
            let by = y + 8 - h;
            let (fg, shadow) = if k < lit {
                (color, 0x1E5C1E)
            } else if lit == 0 {
                (0x5A1010, 0x2A0808)
            } else {
                (0x3F3F3F, 0x1F1F1F)
            };
            self.fill(bx + 1, by + 1, 1, h, shadow);
            self.fill(bx, by, 1, h, fg);
        }
    }

    fn glyph(&mut self, ch: char) -> &Glyph {
        if !self.glyphs.contains_key(&ch) {
            let g = self.raster(ch);
            self.glyphs.insert(ch, g);
        }
        &self.glyphs[&ch]
    }

    fn raster(&self, ch: char) -> Glyph {
        let s = self.s as f32;
        let mc_id = self.minecraft.glyph_id(ch);
        // Police Minecraft : 128 unités par pixel de l'interface, 10 pixels de haut
        // (ascendante moins descendante). Unifont : 4 unités par pixel, 16 pixels de haut,
        // dessinée à demi-taille comme dans le jeu.
        let (font, px, unifont) = if mc_id.0 != 0 {
            (&self.minecraft, 10.0 * s, false)
        } else {
            (&self.unifont, 8.0 * s, true)
        };
        let id = font.glyph_id(ch);
        let glyph = id.with_scale_and_position(PxScale::from(px), point(0.0, BASELINE as f32 * s));

        let mut out = Glyph {
            ox: 0,
            oy: 0,
            w: 0,
            h: 0,
            mask: Vec::new(),
            advance: 0,
        };
        if let Some(outline) = font.outline_glyph(glyph) {
            let b = outline.px_bounds();
            out.ox = b.min.x.round() as i32;
            out.oy = b.min.y.round() as i32;
            out.w = b.width().round() as i32;
            out.h = b.height().round() as i32;
            out.mask = vec![false; (out.w * out.h).max(0) as usize];
            let (w, h) = (out.w, out.h);
            outline.draw(|x, y, cov| {
                if cov > 0.5 && (x as i32) < w && (y as i32) < h {
                    out.mask[(y as i32 * w + x as i32) as usize] = true;
                }
            });
        }

        let units_per_px = if unifont { 8.0 } else { 128.0 };
        out.advance = if ch == ' ' {
            // L'espace du jeu fait 4 pixels ; celui de la police, 2.
            4
        } else if unifont && !out.mask.is_empty() {
            // Le jeu donne aux glyphes Unifont leur largeur dessinée plus un pixel.
            ((out.ox + out.w) as f32 / s).ceil() as i32 + 1
        } else {
            (font.h_advance_unscaled(id) / units_per_px).round() as i32
        };
        out
    }

    fn advance(&mut self, c: &Styled) -> i32 {
        self.glyph(c.ch).advance + i32::from(c.bold)
    }

    fn width(&mut self, text: &[Styled]) -> i32 {
        text.iter().map(|c| self.advance(c)).sum()
    }

    /// Coupe le texte avec « ... » s'il dépasse `max`.
    fn ellipsize(&mut self, text: Vec<Styled>, max: i32) -> Vec<Styled> {
        if self.width(&text) <= max {
            return text;
        }
        let dots = styled("...", text.first().map_or(NAME_COLOR, |c| c.color));
        let budget = max - self.width(&dots);
        let mut out = Vec::new();
        let mut w = 0;
        for c in text {
            let a = self.advance(&c);
            if w + a > budget {
                break;
            }
            w += a;
            out.push(c);
        }
        out.extend(dots);
        out
    }

    /// Lignes du MOTD : coupure aux retours à la ligne, puis au dernier espace avant `max`
    /// (au caractère si un mot est trop long), comme dans le jeu.
    fn wrap(&mut self, text: &[Styled], max: i32) -> Vec<Vec<Styled>> {
        let mut lines = Vec::new();
        for para in text.split(|c| c.ch == '\n') {
            let mut line: Vec<Styled> = Vec::new();
            let mut w = 0;
            for &c in para {
                let a = self.advance(&c);
                if w + a > max && !line.is_empty() {
                    let rest = match line.iter().rposition(|x| x.ch == ' ') {
                        Some(sp) if c.ch != ' ' => {
                            let rest = line.split_off(sp + 1);
                            line.pop();
                            rest
                        }
                        _ => Vec::new(),
                    };
                    lines.push(std::mem::take(&mut line));
                    line = rest;
                    w = self.width(&line);
                    if c.ch == ' ' && line.is_empty() {
                        continue;
                    }
                }
                line.push(c);
                w += a;
            }
            lines.push(line);
        }
        lines
    }

    /// Une ligne de texte, ombre portée d'abord, comme dans le jeu.
    fn draw_line(&mut self, x: i32, top: i32, text: &[Styled]) {
        for shadow in [true, false] {
            let mut pen = x;
            for (i, c) in text.iter().enumerate() {
                let ch = if c.obfuscated {
                    self.scramble(c.ch, i)
                } else {
                    c.ch
                };
                let color = if shadow {
                    (c.color & 0xFCFCFC) >> 2
                } else {
                    c.color
                };
                let off = i32::from(shadow);
                self.draw_glyph(ch, pen + off, top + off, color, c.italic);
                if c.bold {
                    self.draw_glyph(ch, pen + off + 1, top + off, color, c.italic);
                }
                let a = self.advance(c);
                if c.underlined {
                    self.fill(pen - 1 + off, top + LINE - 1 + off, a + 1, 1, color);
                }
                if c.strikethrough {
                    self.fill(pen - 1 + off, top + 4 + off, a + 1, 1, color);
                }
                pen += a;
            }
        }
    }

    fn draw_glyph(&mut self, ch: char, x: i32, top: i32, color: u32, italic: bool) {
        let s = self.s;
        let (ox, oy, w, h, mask) = {
            let g = self.glyph(ch);
            (g.ox, g.oy, g.w, g.h, g.mask.clone())
        };
        for my in 0..h {
            let row = oy + my;
            // Italique du jeu : le haut de la ligne décalé d'un pixel à droite,
            // un quart de pixel de moins par pixel vers le bas.
            let shear = if italic {
                ((1.0 - 0.25 * row as f32 / s as f32) * s as f32).round() as i32
            } else {
                0
            };
            for mx in 0..w {
                if mask[(my * w + mx) as usize] {
                    self.put(x * s + ox + mx + shear, top * s + row, color);
                }
            }
        }
    }

    /// Caractère illisible (`§k`) de même largeur, fixe pour une position donnée afin que
    /// le même MOTD donne la même image.
    fn scramble(&mut self, ch: char, index: usize) -> char {
        let width = self.glyph(ch).advance;
        let candidates: Vec<char> = ('!'..='~')
            .filter(|&c| self.glyph(c).advance == width)
            .collect();
        if candidates.is_empty() {
            return ch;
        }
        let seed = (index as u32).wrapping_mul(2_654_435_761) ^ ch as u32;
        candidates[(seed as usize) % candidates.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card<'a>(motd: &'a serde_json::Value) -> ServerCard<'a> {
        ServerCard {
            name: "play.example.net",
            motd: Some(motd),
            favicon: None,
            players: Some((12, 100)),
            latency_ms: Some(40),
            online: true,
        }
    }

    #[test]
    fn image_has_the_size_of_a_server_list_entry() {
        let motd = serde_json::json!("§aBienvenue");
        for scale in [1, 2, 3] {
            let img = render(&card(&motd), scale);
            assert_eq!(
                img.dimensions(),
                (WIDTH as u32 * scale, HEIGHT as u32 * scale)
            );
        }
    }

    #[test]
    fn minecraft_font_advances_match_the_game() {
        let mut c = Canvas::new(2);
        assert_eq!(c.glyph('A').advance, 6);
        assert_eq!(c.glyph('i').advance, 2);
        assert_eq!(c.glyph(' ').advance, 4);
        // Hors ASCII : Unifont, demi-taille.
        let e = c.glyph('é').advance;
        assert!((4..=7).contains(&e), "é avance de {e}");
    }

    #[test]
    fn motd_text_is_drawn_in_its_color() {
        let motd = serde_json::json!({"text": "Hello", "color": "gold"});
        let img = render(&card(&motd), 2);
        let gold = img
            .pixels()
            .filter(|p| p.0 == [0xFF, 0xAA, 0x00, 255])
            .count();
        assert!(gold > 20, "{gold} pixels dorés");
    }

    #[test]
    fn long_lines_wrap_on_spaces() {
        let mut c = Canvas::new(1);
        let text = styled(&"mot ".repeat(40), GRAY);
        let lines = c.wrap(&text, MOTD_WIDTH);
        assert!(lines.len() > 1);
        for line in &lines {
            assert!(c.width(line) <= MOTD_WIDTH);
            assert_ne!(line.first().map(|c| c.ch), Some(' '));
        }
    }

    #[test]
    fn offline_server_says_so() {
        let img = render(
            &ServerCard {
                name: "down.example.net",
                motd: None,
                favicon: None,
                players: None,
                latency_ms: None,
                online: false,
            },
            2,
        );
        assert!(img.pixels().any(|p| p.0 == [0xAA, 0x00, 0x00, 255]));
    }
}
