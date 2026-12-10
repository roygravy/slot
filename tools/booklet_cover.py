"""The booklet's cover (assets/booklet_cover.png), at the paper's size: run from the repo root.

The main cover (no title) is the spine band and the Game Boy manual's text in white ink over
the wallpaper, which the app draws under it (Roy 26-nov); the card is transparent right of the
band. The title and back covers (RetroAchievements) stay black.

Black and white only (Roy 19-nov): the dark booklet's paper as the black, the light booklet's
paper as the white. A white band at the spine carries the logo running up it; INSTRUCTION
BOOKLET low on the right in the booklet's header caps. Its two corners at the spine are round.
"""
import sys
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

W, H, R = 612, 456, 7
BLACK = (22, 23, 25)     # theme::BOOK_DARK.wash
WHITE = (236, 234, 226)  # theme::BOOK_LIGHT.wash
BAND = 80
LOGO_W = 44              # the logo's height once turned, about half the band

TOP = ["COMPACT VIDEO", "GAME SYSTEM", "SYSTÈME DE JEU", "VIDÉO COMPACT"]
BOTTOM = ["OWNER'S MANUAL", "MODE D'EMPLOI"]

def ink_text(size):
    """White ink with a soft spread edge (no grain) and a drop shadow, on a transparent layer."""
    mask = Image.new("L", size, 0)
    d = ImageDraw.Draw(mask)
    f = ImageFont.truetype("crates/slot-ui/assets/label.ttf", 30 * 4)
    track = 4 * 4
    cx = (BAND + W) / 2 * 4
    def line(text, y):
        tw = sum(f.getlength(c) + track for c in text) - track
        x = cx - tw / 2
        for c in text:
            d.text((x, y * 4), c, font=f, fill=255)
            x += f.getlength(c) + track
    for i, t in enumerate(TOP):
        line(t, 40 + i * 42)
    for i, t in enumerate(BOTTOM):
        line(t, H - 40 - 42 * len(BOTTOM) + i * 42)
    soft = mask.filter(ImageFilter.GaussianBlur(0.9 * 4)).point(lambda v: min(255, int(v * 1.55)))
    ink = ImageChops.lighter(mask.filter(ImageFilter.GaussianBlur(0.35 * 4)), soft.point(lambda v: int(v * 0.55)))
    layer = Image.new("RGBA", size, (0, 0, 0, 0))
    for blur, dy, a in ((5, 3, 0.55), (1.2, 1.5, 0.5)):
        sh = mask.filter(ImageFilter.GaussianBlur(blur * 4))
        sh = ImageChops.offset(sh, 0, int(dy * 4)).point(lambda v, a=a: int(v * a))
        shade = Image.new("RGBA", size, (0, 0, 0, 0))
        shade.putalpha(sh)
        layer.alpha_composite(shade)
    white = Image.new("RGBA", size, (255, 255, 255, 0))
    white.putalpha(ink)
    layer.alpha_composite(white)
    return layer

def main(out, title=None, back=False):
    main_cover = title is None and not back
    img = Image.new("RGBA", (W * 4, H * 4), (0, 0, 0, 0) if main_cover else BLACK + (255,))
    d = ImageDraw.Draw(img)
    if not back:
        d.rectangle((0, 0, BAND * 4, H * 4), fill=WHITE + (255,))
    big = img
    if back:
        # The back (RetroAchievements booklet): as black as the front, the RA mark and
        # "Powered by RetroAchievements" low in the middle in a soft grey.
        GREY = (128, 130, 138)
        ra = Image.open("tools/ra_logo.png").convert("L")
        ra = ra.point(lambda v: 255 - v)
        box = ra.getbbox()
        ra = ra.crop(box)
        rw = 70 * 4
        ra = ra.resize((rw, round(rw * ra.height / ra.width)), Image.LANCZOS)
        cx = (W * 4) // 2
        f = ImageFont.truetype("crates/slot-ui/assets/regular.ttf", 15 * 4)
        text = "Powered by RetroAchievements"
        tw = f.getlength(text)
        gap = 14 * 4
        total = ra.height + gap + 15 * 4
        y0 = H * 4 - 34 * 4 - total
        big.paste(Image.new("RGBA", ra.size, GREY + (255,)), (cx - ra.width // 2, y0), ra)
        d.text((cx - tw / 2, y0 + ra.height + gap), text, font=f, fill=GREY + (255,))
    # the logo, turned to run up the band, in the black
    logo = Image.open("crates/slot-services/web/logo.png").convert("RGBA").getchannel("A")
    L = round(LOGO_W * logo.width / logo.height)
    logo = logo.resize((L * 4, LOGO_W * 4), Image.LANCZOS).rotate(90, expand=True)
    x = (BAND * 4 - logo.width) // 2
    y = (H * 4 - logo.height) // 2
    if not back:
        big.paste(Image.new("RGBA", logo.size, BLACK + (255,)), (x, y), logo)
    if title and not back:
        # A title in the header caps (as INSTRUCTION BOOKLET), sheared to italic, centred on the
        # dark card beside the band (the RetroAchievements booklet's cover:
        # python3 tools/booklet_cover.py out.png "A|B").
        lines = title.split("|")
        track = 3 * 4
        size = 30 * 4
        def width(t, f):
            return sum(f.getlength(c) + track for c in t) - track
        while True:
            f = ImageFont.truetype("crates/slot-ui/assets/label.ttf", size)
            if max(width(t, f) for t in lines) <= (W - BAND - 80) * 4 or size < 80:
                break
            size -= 4
        lh = int(size * 1.35)
        layer = Image.new("RGBA", (W * 4, H * 4), (0, 0, 0, 0))
        ld = ImageDraw.Draw(layer)
        top = (H * 4 - lh * len(lines)) // 2
        cx = (BAND * 4 + W * 4) // 2
        for i, t in enumerate(lines):
            tx = cx - width(t, f) // 2
            for c in t:
                ld.text((tx, top + i * lh), c, font=f, fill=WHITE + (255,))
                tx += f.getlength(c) + track
        shear = 0.2
        mid = top + lh * len(lines) / 2
        layer = layer.transform(layer.size, Image.AFFINE, (1, shear, -shear * mid, 0, 1, 0), Image.BICUBIC)
        img.alpha_composite(layer)
    elif not back:
        img.alpha_composite(ink_text(img.size))
    img = big.resize((W, H), Image.LANCZOS)
    # round corners at the spine
    mask = Image.new("L", (W * 4, H * 4), 255)
    m = ImageDraw.Draw(mask)
    m.rectangle((0, 0, R * 4, R * 4), fill=0)
    m.rectangle((0, H * 4 - R * 4, R * 4, H * 4), fill=0)
    m.ellipse((0, 0, 2 * R * 4, 2 * R * 4), fill=255)
    m.ellipse((0, H * 4 - 2 * R * 4, 2 * R * 4, H * 4), fill=255)
    m.rectangle((R * 4, 0, 2 * R * 4, H * 4), fill=255)
    m.rectangle((0, R * 4, 2 * R * 4, H * 4 - R * 4), fill=255)
    img.putalpha(ImageChops.multiply(img.getchannel("A"), mask.resize((W, H), Image.LANCZOS)))
    img.save(out, optimize=True)

if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "assets/booklet_cover.png", sys.argv[2] if len(sys.argv) > 2 else None, len(sys.argv) > 3 and sys.argv[3] == "back")
