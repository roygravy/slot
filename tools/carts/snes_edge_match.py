"""Give the SNES band's flat parts the Game Boy band's top-edge lighting (Roy 19-dec): every
column of the SNES slot that is plain (no groove, no lid seam) gets the row-by-row difference
between the Game Boy's plain column and its own. Run from assets/: python3 ../tools/carts/snes_edge_match.py"""
import numpy as np
from PIL import Image
ROWS = 20
def load(n): return np.array(Image.open(n + '.png').convert('RGBA')).astype(float)
for mode in ('dark', 'light'):
    g = load('slot_back_' + mode)
    g_prof = g[:ROWS, 20:90, :3].mean(1)          # plain stretch left of the clock
    for layer in ('back', 'front'):
        name = f'slot_{layer}_snes_{mode}'
        s = load(name)
        s_prof = s[:ROWS, 20:90, :3].mean(1)
        delta = g_prof - s_prof                      # ROWS x 3
        flat = np.abs(s[:ROWS, :, :3] - s_prof[:, None, :]).max(axis=(0, 2)) <= 9
        # grow the plain test inwards by 1 px so groove shoulders stay untouched
        ok = flat & np.roll(flat, 1) & np.roll(flat, -1)
        out = s.copy()
        out[:ROWS, ok, :3] += delta[:, None, :]
        out = np.clip(out.round(), 0, 255).astype(np.uint8)
        Image.fromarray(out, 'RGBA').save(name + '.png')
        print(name, int(ok.sum()), 'columns')
