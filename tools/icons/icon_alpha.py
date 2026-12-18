"""Alpha cleanup shared by the icon tools: clears the faint haze that background removal and
Lanczos resizing leave around a subject, then drops any stray specks cut off from it."""
import numpy as np
from PIL import Image

FAINT = 32          # alpha below this (1/8 opacity) is treated as background
SPECK_AT_128 = 4    # islands smaller than this many pixels at 128x128 are dropped; scales with area


def clean_alpha(im):
    from scipy import ndimage
    a = np.asarray(im.convert("RGBA")).copy()
    alpha = a[..., 3]
    alpha[alpha < FAINT] = 0
    lab, n = ndimage.label(alpha > 0)
    if n > 1:
        sizes = ndimage.sum(np.ones_like(alpha), lab, range(1, n + 1))
        min_px = SPECK_AT_128 * alpha.size / (128 * 128)
        for i, s in enumerate(sizes, 1):
            if s < min_px:
                alpha[lab == i] = 0
    return Image.fromarray(a, "RGBA")
