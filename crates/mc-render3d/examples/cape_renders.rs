//! Rendus 3D figés des capes, pour la galerie du site (appelé par apps/web/scripts/capes/render-3d.mjs) :
//! `cargo run --release -p mc-render3d --example cape_renders -- <skin.png> <largeur> <hauteur> <theta> <phi> <surech.> <linéaire 0|1> <cape.png=sortie.webp>...`
//!
//! L'extension de chaque sortie choisit le format (`.webp` sans perte ou `.png`).

use mc_render3d::{render_skin_png, BackEquipment, RenderParams};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 8 {
        eprintln!("usage : cape_renders <skin.png> <largeur> <hauteur> <theta> <phi> <surech.> <linéaire 0|1> <cape.png=sortie>...");
        std::process::exit(2);
    }
    let skin = image::open(&args[0]).expect("skin").to_rgba8();
    // Bras fins (3 px) : la 4ᵉ colonne du dos du bras droit (x = 54..55, y = 20..31) est vide.
    // Lue comme un bras large, elle sortait en bande noire.
    let slim = skin.height() == 64
        && (20..32).all(|y| skin.get_pixel(54, y).0[3] == 0 && skin.get_pixel(55, y).0[3] == 0);
    let number = |i: usize| {
        args[i]
            .parse::<f32>()
            .unwrap_or_else(|_| panic!("argument {i} : nombre attendu"))
    };
    let (width, height) = (number(1) as u32, number(2) as u32);
    let (theta, phi) = (number(3).to_radians(), number(4).to_radians());
    let supersample = number(5) as u32;
    let linear_downsample = args[6] == "1";

    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    for pair in &args[7..] {
        let (cape_path, out_path) = pair.split_once('=').expect("cape.png=sortie attendu");
        let params = RenderParams {
            width,
            height,
            slim,
            theta,
            phi,
            cape_rgba: Some(image::open(cape_path).expect("cape").to_rgba8()),
            back_equipment: BackEquipment::Cape,
            supersample,
            linear_downsample,
            ..Default::default()
        };
        let png = runtime
            .block_on(render_skin_png(&skin, &params))
            .expect("rendu");
        if out_path.ends_with(".png") {
            std::fs::write(out_path, png).expect("écriture");
        } else {
            image::load_from_memory(&png)
                .expect("relecture")
                .save(out_path)
                .expect("écriture");
        }
        println!("{out_path}");
    }
}
