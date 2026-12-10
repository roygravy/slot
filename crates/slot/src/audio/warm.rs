/// Soft high-cut on the output: one gentle pole, so thin treble loses its edge and the rest stays as is.
pub struct Warm {
    a: f32,
    last: [f32; 2],
}

pub const CUTOFF_HZ: f32 = 5000.0;

impl Warm {
    pub fn new(rate: u32) -> Self {
        let a = 1.0 - (-std::f32::consts::TAU * CUTOFF_HZ / rate.max(1) as f32).exp();
        Warm { a, last: [0.0; 2] }
    }

    /// `samples` is interleaved stereo.
    pub fn apply(&mut self, samples: &mut [i16]) {
        for frame in samples.chunks_exact_mut(2) {
            for (s, y) in frame.iter_mut().zip(self.last.iter_mut()) {
                *y += self.a * (*s as f32 - *y);
                *s = *y as i16;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_bass_and_softens_treble() {
        let rate = 32_768u32;
        let amp = |hz: f32| {
            let mut w = Warm::new(rate);
            let mut v: Vec<i16> = (0..rate as usize)
                .flat_map(|n| {
                    let s = (8000.0 * (std::f32::consts::TAU * hz * n as f32 / rate as f32).sin()) as i16;
                    [s, s]
                })
                .collect();
            w.apply(&mut v);
            v[v.len() / 2..].iter().map(|s| s.unsigned_abs()).max().unwrap() as f32 / 8000.0
        };
        assert!(amp(200.0) > 0.98);
        assert!(amp(14_000.0) < 0.5);
    }
}
