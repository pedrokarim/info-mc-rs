//! Rendu d'une skin locale, pour vérifier le maillage sans passer par l'API :
//! `cargo run -p mc-render3d --example render -- skin.png sortie.png [theta] [phi] [cape.png] [cape|elytra] [slim]`

use mc_render3d::{render_skin_png, BackEquipment, RenderParams};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let skin = image::open(&args[0]).expect("skin").to_rgba8();
    let out = &args[1];
    let deg = |i: usize, d: f32| {
        args.get(i)
            .and_then(|a| a.parse::<f32>().ok())
            .unwrap_or(d)
            .to_radians()
    };
    let cape_rgba = args
        .get(4)
        .filter(|a| !a.is_empty())
        .map(|p| image::open(p).expect("cape").to_rgba8());
    let back_equipment = match args.get(5).map(String::as_str) {
        Some("elytra") => BackEquipment::Elytra,
        Some("cape") => BackEquipment::Cape,
        _ => BackEquipment::None,
    };
    let params = RenderParams {
        width: 300,
        height: 400,
        slim: args.get(6).is_some_and(|a| a == "slim"),
        theta: deg(2, 30.0),
        phi: deg(3, 21.0),
        cape_rgba,
        back_equipment,
        ..Default::default()
    };
    let png = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(render_skin_png(&skin, &params))
        .expect("rendu");
    std::fs::write(out, png).expect("écriture");
}
