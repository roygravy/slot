//! Wear on the cart faces, from the wear book in Config/wear.tsv: a hidden easter egg, always
//! on, no setting (Roy, xg1). Dust is gone for now (xg2); only `SLOT_FAKE_AGE` still draws it.

use std::path::Path;

use slot_store::wear::{key, WearBook};
use slot_store::Cart;
use slot_ui::{cart_face_aged, cart_face_rest, CartFace};

/// A fixed seed per cart, so a cart's dust never changes between builds.
pub fn seed_of(stem: &str) -> u64 {
    stem.bytes().fold(0xCBF2_9CE4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01B3))
}

/// `SLOT_FAKE_AGE=dust,wear`, for simulator previews.
pub fn forced() -> Option<(u8, u8)> {
    let v = std::env::var("SLOT_FAKE_AGE").ok()?;
    let (d, w) = v.split_once(',')?;
    Some((d.trim().parse().unwrap_or(0), w.trim().parse().unwrap_or(0)))
}

/// `(dust, wear)` of a cart. `SLOT_FAKE_AGE=dust,wear` forces both, for simulator previews.
pub fn levels(root: &Path, cart: &Cart) -> (u8, u8) {
    if let Some(forced) = forced() {
        return forced;
    }
    let book = WearBook::read(root);
    let k = key(cart.platform, &cart.stem);
    // Sonic & Knuckles wears with its own play time and that of every game locked on to it.
    (0, if slot_ui::is_sk(cart) { book.sk_wear_level(&k) } else { book.wear_level(&k) })
}

/// The Pinball cart's second face, at its resting size on the shelf, worn like the first.
pub fn rest_face(root: &Path, cart: &Cart) -> Option<CartFace> {
    let (_, wear) = levels(root, cart);
    cart_face_rest(cart, wear, seed_of(&cart.stem))
}

/// The cart's face with its dust and wear baked in.
pub fn face(root: &Path, cart: &Cart, art: Option<Vec<u8>>) -> CartFace {
    let (dust, wear) = levels(root, cart);
    let seed = seed_of(&cart.stem);
    if cart.platform != slot_store::Platform::Psx {
        return cart_face_aged(cart, art, dust, wear, seed);
    }
    // A disc is expensive to draw (a second or more on the console): kept on the card.
    let fnv = |h: u64, b: &[u8]| b.iter().fold(h, |h, b| (h ^ *b as u64).wrapping_mul(0x0000_0100_0000_01B3));
    let mut key = fnv(0xCBF2_9CE4_8422_2325, DISC_CACHE_VERSION.as_bytes());
    key = fnv(key, format!("{cart:?}/{dust}/{wear}").as_bytes());
    key = fnv(key, art.as_deref().unwrap_or_default());
    let path = root.join("System/Cache/Discs").join(format!("{}.rgba", cart.stem));
    if let Ok(bytes) = std::fs::read(&path) {
        if bytes.len() > 16 && bytes[..8] == key.to_le_bytes() {
            let w = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
            let h = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
            if bytes.len() == 16 + (w * h * 4) as usize {
                return CartFace { rgba: bytes[16..].to_vec(), w, h };
            }
        }
    }
    let face = cart_face_aged(cart, art, dust, wear, seed);
    let mut bytes = Vec::with_capacity(16 + face.rgba.len());
    bytes.extend_from_slice(&key.to_le_bytes());
    bytes.extend_from_slice(&face.w.to_le_bytes());
    bytes.extend_from_slice(&face.h.to_le_bytes());
    bytes.extend_from_slice(&face.rgba);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = slot_store::atomic_write(&path, &bytes) {
        eprintln!("slot: disc cache: {}: {e}", path.display());
    }
    face
}

/// Raise when the way a disc is drawn changes, so the kept ones are drawn again.
const DISC_CACHE_VERSION: &str = "disc-2";
