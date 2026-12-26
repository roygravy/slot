"""Sonic & Knuckles label variants: the 358x48 logo block of the cart art, replaced by Roy's
photos (Japan, Europe). Writes assets/md_sk_neutral_{eu,jp}.png and sk_band_{front,back_N}_{eu,jp}.png.
Only the sticker (a pill) is replaced, the housing round it stays. The USA label is the art as drawn. Run from the repo root: python3 tools/carts/sk_labels/make.py"""
from PIL import Image, ImageDraw
import numpy as np, os
A = 'assets/'
H = os.path.dirname(__file__) + '/'
BW, BH = 358, 48
# photo crop (x0, x1, y0, y1): the photo's cart width -> 358, the sticker centred in 48 rows
PHOTOS = {'jp': ('photo_jp.png', 1, 997, 160, 294), 'eu': ('photo_eu.png', 1, 779, 131, 236)}
# the sticker itself in photo pixels (left, top, right, bottom): only this is replaced, as a pill
STICKER = {'jp': (34, 183, 964, 271), 'eu': (25, 144, 755, 222)}
def block(key):
    f, x0, x1, y0, y1 = PHOTOS[key]
    im = Image.open(H + f).convert('RGBA').crop((x0, y0, x1, y1))
    rgba = np.array(im.resize((BW, BH), Image.LANCZOS))
    l, t, r, b = STICKER[key]
    # supersampled pill mask in photo pixels, then down to the block
    big = Image.new('L', ((x1 - x0) * 4, (y1 - y0) * 4), 0)
    ImageDraw.Draw(big).rounded_rectangle(((l - x0) * 4, (t - y0) * 4, (r - x0) * 4, (b - y0) * 4), radius=(b - t) * 2, fill=255)
    rgba[..., 3] = np.array(big.resize((BW, BH), Image.LANCZOS))
    return rgba
def patch(src, dst, at, blk):
    a = np.array(Image.open(A + src).convert('RGBA'))
    x, y = at
    reg = a[y:y + BH, x:x + BW]
    m = (blk[..., 3:4] / 255.0)           # the sticker's pill: the photo inside it, the art outside
    reg[..., :3] = (reg[..., :3] * (1 - m) + blk[..., :3] * m).round().astype(np.uint8)
    Image.fromarray(a).save(A + dst)
for key in PHOTOS:
    b = block(key)
    patch('md_sk_neutral.png', f'md_sk_neutral_{key}.png', (0, 67), b)
    patch('sk_band_front.png', f'sk_band_front_{key}.png', (181, 75), b)
    for i in range(9):
        patch(f'sk_band_back_{i}.png', f'sk_band_back_{i}_{key}.png', (181, 75), b)
