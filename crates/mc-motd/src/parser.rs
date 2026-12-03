use crate::types::{McColor, MotdNode, MotdStyle, code_to_color};

/// Parse a MOTD from a serde_json::Value (either a plain string or a Chat Component).
pub fn parse_motd(value: &serde_json::Value) -> Vec<MotdNode> {
    let mut nodes = Vec::new();

    match value {
        serde_json::Value::String(s) => {
            parse_legacy_string(s, &MotdStyle::default(), &mut nodes);
        }
        serde_json::Value::Object(_) => {
            let style = MotdStyle::default();
            parse_component(value, &style, &mut nodes);
        }
        serde_json::Value::Array(arr) => {
            let style = MotdStyle::default();
            for item in arr {
                parse_component(item, &style, &mut nodes);
            }
        }
        _ => {}
    }

    nodes
}

/// Lit une chaîne aux codes de formatage `§`, en partant du style `base`.
///
/// Seul `§` est un code : les serveurs traduisent `&` avant d'envoyer le MOTD, et un `&`
/// qui reste (« Survie & Créatif ») est du texte. Un code de couleur remet le formatage à
/// zéro, comme dans le jeu. `§x§R§R§G§G§B§B` est la couleur hexadécimale de BungeeCord.
fn parse_legacy_string(input: &str, base: &MotdStyle, nodes: &mut Vec<MotdNode>) {
    let mut current_text = String::new();
    let mut style = base.clone();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c != '§' || i + 1 >= chars.len() {
            current_text.push(c);
            i += 1;
            continue;
        }

        if !current_text.is_empty() {
            nodes.push(MotdNode {
                text: std::mem::take(&mut current_text),
                style: style.clone(),
            });
        }

        let code = chars[i + 1];
        i += 2;
        match code {
            'l' | 'L' => style.bold = true,
            'o' | 'O' => style.italic = true,
            'n' | 'N' => style.underlined = true,
            'm' | 'M' => style.strikethrough = true,
            'k' | 'K' => style.obfuscated = true,
            'r' | 'R' => style = MotdStyle::default(),
            'x' | 'X' => {
                if let Some(hex) = bungee_hex(&chars[i..]) {
                    style = MotdStyle {
                        color: Some(McColor::Hex(format!("#{hex}"))),
                        ..MotdStyle::default()
                    };
                    i += 12;
                }
            }
            _ => {
                if let Some(color_name) = code_to_color(code) {
                    style = MotdStyle {
                        color: Some(McColor::Named(color_name.to_string())),
                        ..MotdStyle::default()
                    };
                }
            }
        }
    }

    if !current_text.is_empty() {
        nodes.push(MotdNode {
            text: current_text,
            style,
        });
    }
}

/// Les six chiffres de `§R§G§B…` qui suivent un `§x`, ou `None` si la suite est incomplète.
fn bungee_hex(rest: &[char]) -> Option<String> {
    if rest.len() < 12 {
        return None;
    }
    let mut hex = String::with_capacity(6);
    for pair in rest[..12].chunks(2) {
        if pair[0] != '§' || !pair[1].is_ascii_hexdigit() {
            return None;
        }
        hex.push(pair[1].to_ascii_uppercase());
    }
    Some(hex)
}

/// Parse a Chat Component JSON object recursively.
fn parse_component(value: &serde_json::Value, parent_style: &MotdStyle, nodes: &mut Vec<MotdNode>) {
    let obj = match value {
        serde_json::Value::String(s) => {
            // Chaîne nue dans un tableau `extra` : elle hérite du style du parent.
            parse_legacy_string(s, parent_style, nodes);
            return;
        }
        serde_json::Value::Object(obj) => obj,
        _ => return,
    };

    // Build style for this component, inheriting from parent
    let mut style = parent_style.clone();

    // La couleur finit dans un attribut `style` du site : seules une couleur nommée connue
    // et une couleur `#RRGGBB` sont gardées, jamais la chaîne telle que le serveur l'envoie.
    if let Some(color) = obj.get("color").and_then(|v| v.as_str()) {
        if let Some(hex) = color.strip_prefix('#') {
            if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
                style.color = Some(McColor::Hex(format!("#{}", hex.to_ascii_uppercase())));
            }
        } else if crate::types::is_named_color(color) {
            style.color = Some(McColor::Named(color.to_string()));
        }
    }

    if let Some(b) = obj.get("bold").and_then(|v| v.as_bool()) {
        style.bold = b;
    }
    if let Some(b) = obj.get("italic").and_then(|v| v.as_bool()) {
        style.italic = b;
    }
    if let Some(b) = obj.get("underlined").and_then(|v| v.as_bool()) {
        style.underlined = b;
    }
    if let Some(b) = obj.get("strikethrough").and_then(|v| v.as_bool()) {
        style.strikethrough = b;
    }
    if let Some(b) = obj.get("obfuscated").and_then(|v| v.as_bool()) {
        style.obfuscated = b;
    }

    // Le texte peut lui-même porter des codes `§`, lus à partir du style du composant.
    if let Some(text) = obj.get("text").and_then(|v| v.as_str()) {
        parse_legacy_string(text, &style, nodes);
    }

    // Process "extra" children
    if let Some(extra) = obj.get("extra").and_then(|v| v.as_array()) {
        for child in extra {
            parse_component(child, &style, nodes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_legacy_string() {
        let mut nodes = Vec::new();
        parse_legacy_string("§6§lHypixel §eNetwork", &MotdStyle::default(), &mut nodes);

        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].text, "Hypixel ");
        assert!(nodes[0].style.bold);
        assert_eq!(nodes[1].text, "Network");
        assert!(!nodes[1].style.bold); // color code resets bold
    }

    #[test]
    fn test_parse_component() {
        let json = serde_json::json!({
            "text": "",
            "extra": [
                {"text": "Hello ", "color": "gold", "bold": true},
                {"text": "World", "color": "green"}
            ]
        });

        let nodes = parse_motd(&json);
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].text, "Hello ");
        assert!(nodes[0].style.bold);
        assert_eq!(nodes[1].text, "World");
        assert!(!nodes[1].style.bold);
    }

    #[test]
    fn test_parse_plain_string() {
        let json = serde_json::Value::String("§aHello §bWorld".to_string());
        let nodes = parse_motd(&json);
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].text, "Hello ");
        assert_eq!(nodes[1].text, "World");
    }

    #[test]
    fn test_reset_code() {
        let mut nodes = Vec::new();
        parse_legacy_string("§l§oBold Italic§rNormal", &MotdStyle::default(), &mut nodes);

        assert_eq!(nodes.len(), 2);
        assert!(nodes[0].style.bold);
        assert!(nodes[0].style.italic);
        assert!(!nodes[1].style.bold);
        assert!(!nodes[1].style.italic);
    }

    #[test]
    fn ampersand_is_plain_text() {
        let nodes = parse_motd(&serde_json::json!("Survie & Créatif &c"));
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].text, "Survie & Créatif &c");
    }

    #[test]
    fn bungee_hex_colors() {
        let nodes = parse_motd(&serde_json::json!("§x§f§f§8§8§0§0Orange§x§1§2§3"));
        assert_eq!(nodes[0].text, "Orange");
        assert!(matches!(&nodes[0].style.color, Some(McColor::Hex(h)) if h == "#FF8800"));
    }

    #[test]
    fn bare_strings_and_text_inherit_the_component_style() {
        // MOTD de 2b2t : des chaînes nues au milieu de `extra`.
        let json = serde_json::json!({
            "extra": [
                {"bold": true, "color": "gray", "text": "2B "},
                "\n",
                {"underlined": true, "color": "green", "extra": ["status", {"text": "§lX"}]}
            ],
            "text": ""
        });
        let nodes = parse_motd(&json);
        let texts: Vec<&str> = nodes.iter().map(|n| n.text.as_str()).collect();
        assert_eq!(texts, ["2B ", "\n", "status", "X"]);
        assert!(nodes[2].style.underlined);
        assert!(matches!(&nodes[2].style.color, Some(McColor::Named(c)) if c == "green"));
        assert!(nodes[3].style.underlined && nodes[3].style.bold);
    }

    #[test]
    fn hostile_colors_are_dropped() {
        let json = serde_json::json!({"extra": [
            {"text": "a", "color": "#fff\" onmouseover=\"alert(1)"},
            {"text": "b", "color": "red;background:url(x)"},
            {"text": "c", "color": "#12abEF"}
        ], "text": ""});
        let nodes = parse_motd(&json);
        assert!(nodes[0].style.color.is_none());
        assert!(nodes[1].style.color.is_none());
        assert!(matches!(&nodes[2].style.color, Some(McColor::Hex(h)) if h == "#12ABEF"));
    }
}
