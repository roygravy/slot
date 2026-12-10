//! Booklet covers for a few games, the way the device makes them: booklet-cover OUT GB "Tetris (World)" ...
use slot_store::{Cart, Platform};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = std::path::PathBuf::from(&args[0]);
    let mut d = slot_labels::Downloader::default();
    for pair in args[1..].chunks(2) {
        let platform = match pair[0].as_str() {
            "GB" => Platform::Gb,
            "GBC" => Platform::Gbc,
            "GBA" => Platform::Gba,
            "NES" => Platform::Nes,
            _ => Platform::Snes,
        };
        let band: Option<&[u8]> = match platform {
            Platform::Gb => Some(include_bytes!("../../../assets/booklet_band_gb.png")),
            Platform::Gbc => Some(include_bytes!("../../../assets/booklet_band_gbc_alu.png")),
            Platform::Gba => Some(include_bytes!("../../../assets/booklet_band_gba.png")),
            _ => None,
        };
        let cart = Cart {
            platform,
            stem: pair[1].clone(),
            rom: root.join(format!("{}.rom", pair[1])),
            label: None,
            title: pair[1].clone(),
            code: String::new(),
            shell: None,
            marker: None,
        };
        // CHOOSE=<region>: the cart wears that region's label, as if picked in the studio.
        let chosen = std::env::var("CHOOSE").ok().filter(|_| platform == Platform::Snes).and_then(|region| {
            d.versions(&cart).ok()?.into_iter().find(|v| v.region == region).map(|v| v.png)
        });
        match d.booklet_cover(&root, &cart, band, include_bytes!("../../../assets/booklet_instruction.png"), (612, 428), chosen.as_deref()) {
            Ok(p) => println!("{}", p.display()),
            Err(e) => println!("{}: {e}", pair[1]),
        }
    }
}
