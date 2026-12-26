"""Adds the SNES/NES carts' fine plastic grain to the Mega Drive carts' neutral faces
(Genesis US/EU and Japan; S&K softer, as black). Run from the repo root; seeds fixed so a rerun
on the original art gives the same result."""
import sys
import numpy as np
from PIL import Image

JOBS = {  # file: grain amplitude (grey levels, before the face is coloured)
    "md_neutral": 2.0, "md_jp_neutral": 2.0,
    "md_sk_neutral": 0.5, "md_sk_neutral_eu": 0.5, "md_sk_neutral_jp": 0.5,
}
def grain(h, w, s, seed):
    r = np.random.default_rng(seed).normal(0, 1, (h, w)).astype(np.float32)
    k = np.exp(-np.arange(-3, 4) ** 2 / (2 * 0.8 ** 2)); k /= k.sum()
    g = np.apply_along_axis(lambda v: np.convolve(v, k, "same"), 0, r)
    g = np.apply_along_axis(lambda v: np.convolve(v, k, "same"), 1, g)
    return g / g.std() * s
for i, (name, amp) in enumerate(JOBS.items()):
    p = f"assets/{name}.png"
    im = np.array(Image.open(p).convert("RGBA"))
    h, w = im.shape[:2]
    n = grain(h, w, amp, 11 + i)
    a = (im[..., 3:4].astype(np.float32) / 255)
    rgb = im[..., :3].astype(np.float32) + n[..., None] * a
    im[..., :3] = np.clip(rgb.round(), 0, 255).astype(np.uint8)
    Image.fromarray(im, "RGBA").save(p)
    print(name)
