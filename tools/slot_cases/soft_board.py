"""What shows through the clear slots' plastic (board, plate, connector), a little out of focus
(Roy 22-dec). Only that: the plastic's own walls, ribs, glints and shadows are drawn sharp."""
import numpy as np
from scipy.ndimage import gaussian_filter

SOFT = 0.55      # px, what is on the board
OUTLINE = 1.0   # px, the board's own outline: a step that strong still looks hard at SOFT
BARE = 0.27     # how dense the back's plastic is with nothing behind it


def soft_board(behind, inside, rgb, clear, tb, t, a, through=1.0):
    """The back's colour and alpha: plastic `rgb` over the softened `inside` where something is
    `behind` it, running softly over into the plastic alone (`clear`)."""
    def soft(v, s):
        w = gaussian_filter(behind.astype(np.float32), s)[..., None]
        return gaussian_filter(v * behind[..., None], (s, s, 0)) / np.maximum(w, 1e-4)
    m = gaussian_filter(behind.astype(np.float32), OUTLINE)[..., None]
    ish = np.where(behind[..., None], soft(inside, SOFT), soft(inside, OUTLINE))
    tb, a = tb[..., None], a[..., None]
    bare = np.maximum(t[..., None], BARE * a)
    board = (rgb * tb + (1 - tb) * ish) * through
    al = m * a + (1 - m) * bare
    col = (board * m * a + clear * (1 - m) * bare) / np.maximum(al, 1e-6)
    return col, al[..., 0]
