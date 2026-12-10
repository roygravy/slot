use slot_gfx::{blit_rect, blit_rect_fit, fit_rect, fit_scale};

#[test]
fn integer_scale_never_fractional() {
    assert_eq!(fit_scale(1440, 960), 2);
    assert_eq!(fit_scale(1500, 1000), 2);
    assert_eq!(fit_scale(700, 400), 1);
    assert_eq!(fit_scale(2160, 1440), 3);
}

#[test]
fn integer_scale_is_limited_by_the_tighter_axis() {
    assert_eq!(fit_scale(2160, 960), 2);
    assert_eq!(fit_scale(1440, 1440), 2);
}

