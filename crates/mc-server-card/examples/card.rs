//! Rendu d'une réponse `/api/v1/server/…` enregistrée en JSON, pour vérifier l'image sans
//! lancer l'API : `cargo run -p mc-server-card --example card -- serveur.json sortie.png [échelle]`

use mc_server_card::{ServerCard, render_png};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&args[0]).expect("lecture")).expect("JSON");
    let raw = json["motd"]["raw"].as_str().unwrap_or_default();
    // `raw` porte le composant JSON en texte, ou la chaîne à codes `§`.
    let motd = serde_json::from_str::<serde_json::Value>(raw)
        .ok()
        .filter(|v| v.is_object() || v.is_array())
        .unwrap_or_else(|| serde_json::Value::String(raw.to_string()));
    let players = json["players"]["online"].as_i64().map(|o| {
        (
            o as i32,
            json["players"]["max"].as_i64().unwrap_or(0) as i32,
        )
    });
    let card = ServerCard {
        name: json["address"]["hostname"].as_str().unwrap_or("?"),
        motd: Some(&motd),
        favicon: json["favicon"].as_str(),
        players,
        latency_ms: json["latency_ms"].as_u64(),
        online: json["online"].as_bool().unwrap_or(false),
    };
    let scale = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2);
    std::fs::write(&args[1], render_png(&card, scale)).expect("écriture");
}
