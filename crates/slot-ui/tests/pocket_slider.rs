use slot_ui::*;

/// The one image lies on a grey as the 1-pixel draws do, to within one level.
#[test]
fn pocket_image_matches_the_pixel_draws() {
    let (w, h) = (POCKET_IMG_W as usize, POCKET_IMG_H as usize);
    let img = pocket_slider_image();
    for bg in [30.0f32, 120.0, 230.0] {
        let mut direct = vec![bg; w * h * 3];
        let n = pocket_slider_pixels().len();
        assert!(n > 800, "pixels: {n}");
        for (x, y, c) in pocket_slider_pixels() {
            let i = (y as usize * w + x as usize) * 3;
            for k in 0..3 {
                direct[i + k] = c[k] * 255.0 * c[3] + direct[i + k] * (1.0 - c[3]);
            }
        }
        let mut worst = 0.0f32;
        for i in 0..w * h {
            let al = f32::from(img[i * 4 + 3]) / 255.0;
            for k in 0..3 {
                let via = f32::from(img[i * 4 + k]) * al + bg * (1.0 - al);
                worst = worst.max((via - direct[i * 3 + k]).abs());
            }
        }
        println!("grey {bg}: worst {worst}");
        assert!(worst < 1.01, "worst difference {worst} on grey {bg}");
    }
}
