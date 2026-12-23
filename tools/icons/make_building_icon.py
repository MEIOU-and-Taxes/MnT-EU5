"""Compose a ladder building icon the vanilla way: the goods icon at 80% in the top left corner,
plus one to four tier bars over the bottom right corner.

Run with the ~/ai venv or any python with Pillow and numpy:
  python make_building_icon.py --name mnt_sand_screening_works --good sand --tier 2
Tier icons use vanilla's goods icon by default, so every tier icon in the mod matches. --image takes any
other art instead: a file path (DDS or PNG) or an icon name, found in the mod's icons first, then vanilla's:
  python make_building_icon.py --name mnt_x_works --image RGO_building_stone --tier 2 The tier bars live in
assets/bars_<tier>.png. --extract-bars cuts them from the vanilla cloth ladder (cloth_guild,
cloth_workshop, cloth_manufactory, textile_mill), where the cloth art leaves the bottom right corner clear.
The output is an uncompressed DDS with a full mip chain in main_menu/gfx/interface/icons/buildings/<name>.dds.
Check a new tier icon against mnt_wheat_field_drainage (tier 2) or mnt_wheat_seed_drills (tier 3):
the bar pixels must not differ. Deploy afterwards with pdx-deploy.

Provisions converters use --provisions-input instead of --good and --tier: the good it converts
in the top left, with the food apple in the bottom right:
  python make_building_icon.py --name fishmonger --provisions-input fish --main-scale 0.75
Add --base-building to put a vanilla building's art on top, the good bottom left and the apple bottom right:
  python make_building_icon.py --name windmill --provisions-input wheat --base-building windmill
The provisions import and export markets use vanilla's market art with the apple in the top right:
  python make_building_icon.py --name provisions_export_market --apple-corner export_market

--corner-image puts any other icon in the bottom right of --image, in place of the tier bars. Modifier icons use it
with --out, because they live in their own folder:
  python make_building_icon.py --name local_crown_salary --image global_crown_estate_power --corner-image resources/gold.dds --out main_menu/gfx/interface/icons/modifier_types
"""
import argparse, os, struct
from collections import deque

import numpy as np
from PIL import Image, ImageFilter

from icon_alpha import clean_alpha

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.join(HERE, "assets")
MOD_ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
ICON_DIR = os.path.join(MOD_ROOT, "main_menu", "gfx", "interface", "icons")
VANILLA = "/mnt/d/Program Files (x86)/Steam/steamapps/common/Europa Universalis V/game/main_menu/gfx/interface/icons"
ICON_SIZE = 128
# Vanilla guild icons (cloth_guild, tannery, brewery) draw the goods art at this scale, at 0,0
GOODS_SCALE = 0.8
BAR_SOURCES = {1: "cloth_guild", 2: "cloth_workshop", 3: "cloth_manufactory", 4: "textile_mill"}


def bar_group(a):
    """The connected opaque shape that holds the bottom right corner: the bars and their outline."""
    opaque = a[..., 3] > 8
    h, w = opaque.shape
    seed = next((y, x) for y in range(h - 1, h // 2, -1) for x in range(w - 1, w // 2, -1) if opaque[y, x])
    keep = np.zeros_like(opaque)
    queue = deque([seed])
    keep[seed] = True
    while queue:
        y, x = queue.popleft()
        for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            ny, nx = y + dy, x + dx
            if 0 <= ny < h and w // 2 <= nx < w and h // 2 <= ny and opaque[ny, nx] and not keep[ny, nx]:
                keep[ny, nx] = True
                queue.append((ny, nx))
    return keep


def extract_bars():
    os.makedirs(ASSETS, exist_ok=True)
    for tier, name in BAR_SOURCES.items():
        a = np.asarray(Image.open(os.path.join(VANILLA, "buildings", name + ".dds")).convert("RGBA"))
        keep = bar_group(a)
        # The outline can touch the cloth art above and left of the bars, so everything outside the
        # copper plaques, plus the outline's width, is cut
        r, g, b = (a[..., i].astype(int) for i in range(3))
        copper = keep & (r > 150) & (r > g + 20) & (g > b)
        rows, cols = np.nonzero(copper.sum(1) >= 4)[0], np.nonzero(copper.sum(0) >= 4)[0]
        keep[: rows.min() - 3] = False
        keep[:, : cols.min() - 3] = False
        out = np.zeros_like(a)
        out[keep] = a[keep]
        Image.fromarray(out, "RGBA").save(os.path.join(ASSETS, f"bars_{tier}.png"))
        ys, xs = np.nonzero(keep)
        print(f"tier {tier}: bars from {name}, x {xs.min()}-{xs.max()}, y {ys.min()}-{ys.max()}, {keep.sum()} px")


def mip_chain(arr):
    """Premultiplied 2x2 box downsampling down to 1x1, so no halo appears at small sizes. arr is float RGBA in 0..1."""
    levels = [arr]
    premul = np.dstack([arr[..., :3] * arr[..., 3:4], arr[..., 3:4]])
    while premul.shape[0] > 1:
        premul = premul.reshape(premul.shape[0] // 2, 2, premul.shape[1] // 2, 2, 4).mean(axis=(1, 3))
        a = premul[..., 3:4]
        rgb = np.where(a > 1e-4, premul[..., :3] / np.maximum(a, 1e-4), 0)
        levels.append(np.dstack([rgb, a]))
    return levels


def write_dds(path, levels):
    """Uncompressed 32-bit BGRA DDS with a mip chain, which the engine reads like vanilla's DXT5."""
    h, w = levels[0].shape[:2]
    flags = 0x1 | 0x2 | 0x4 | 0x1000 | 0x8 | 0x20000  # caps, height, width, pixelformat, pitch, mipmapcount
    pixel_format = struct.pack("<II4sIIIII", 32, 0x41, b"\0\0\0\0", 32, 0x00FF0000, 0x0000FF00, 0x000000FF, 0xFF000000)
    caps = 0x1000 | 0x8 | 0x400000  # texture, complex, mipmap
    header = struct.pack("<4sIIIIIII", b"DDS ", 124, flags, h, w, w * 4, 0, len(levels))
    header += b"\0" * 44 + pixel_format + struct.pack("<IIIII", caps, 0, 0, 0, 0)
    with open(path, "wb") as f:
        f.write(header)
        for lvl in levels:
            px = np.round(np.clip(lvl, 0, 1) * 255).astype(np.uint8)
            f.write(px[..., [2, 1, 0, 3]].tobytes())


def find_image(image):
    """A file path as given, a path inside the icons folder, or an icon name. The mod's icons come first, then vanilla's."""
    if os.path.isfile(image):
        return image
    for base in (ICON_DIR, VANILLA):
        if os.path.isfile(os.path.join(base, image)):
            return os.path.join(base, image)
        for folder, _, files in os.walk(base):
            for ext in (".dds", ".png"):
                if image + ext in files:
                    return os.path.join(folder, image + ext)
    raise SystemExit(f"no icon named {image}")


def compose(name, good, tier, out=None, image=None):
    art = find_image(image) if image else os.path.join(VANILLA, "trade_goods", f"icon_goods_{good}.dds")
    goods = Image.open(art).convert("RGBA")
    size = round(ICON_SIZE * GOODS_SCALE)
    icon = Image.new("RGBA", (ICON_SIZE, ICON_SIZE), (0, 0, 0, 0))
    icon.alpha_composite(goods.resize((size, size), Image.LANCZOS), (0, 0))
    icon.alpha_composite(Image.open(os.path.join(ASSETS, f"bars_{tier}.png")).convert("RGBA"))
    dest = os.path.join(out or os.path.join(ICON_DIR, "buildings"), f"{name}.dds")
    os.makedirs(os.path.dirname(dest), exist_ok=True)
    write_dds(dest, mip_chain(np.asarray(icon).astype(np.float32) / 255.0))
    print(f"wrote {dest}")
    return icon


PROVISIONS_SCALE = 0.85
INPUT_SCALE = 0.5
APPLE_SCALE = 0.425


def goods_icon(good):
    """The mod's goods icon, or vanilla's when the mod has none. A file path gives that art instead."""
    if os.path.isfile(good):
        return clean_alpha(Image.open(good))
    for base in (ICON_DIR, VANILLA):
        path = os.path.join(base, "trade_goods", f"icon_goods_{good}.dds")
        if os.path.exists(path):
            return clean_alpha(Image.open(path))
    raise SystemExit(f"no goods icon for {good}")


def food_apple():
    """Vanilla's green apple, the food map mode icon."""
    return clean_alpha(Image.open(os.path.join(VANILLA, "map_modes", "food.dds")))


SHADOW_BLUR = 3
SHADOW_OFFSET = (-1, 2)
SHADOW_OPACITY = 0.75


def with_shadow(icon, part, pos):
    """Put part on icon over a soft dark shadow, so it stands off the art behind it."""
    shadow = Image.new("RGBA", icon.size, (0, 0, 0, 0))
    alpha = part.getchannel("A").point(lambda a: round(a * SHADOW_OPACITY))
    shadow.paste(Image.new("RGBA", part.size, (0, 0, 0, 255)), (pos[0] + SHADOW_OFFSET[0], pos[1] + SHADOW_OFFSET[1]), alpha)
    icon.alpha_composite(shadow.filter(ImageFilter.GaussianBlur(SHADOW_BLUR)))
    icon.alpha_composite(part, pos)


def place_level(icon, part, x, centre_y):
    """Put part at x, with the middle of its drawn area on row centre_y, kept inside the icon."""
    _, top, _, bottom = part.getchannel("A").getbbox()
    y = round(centre_y - (top + bottom) / 2)
    with_shadow(icon, part, (x, min(max(y, -top), icon.height - bottom)))


def save_icon(icon, name, out):
    icon = clean_alpha(icon)
    dest = os.path.join(out or os.path.join(ICON_DIR, "buildings"), f"{name}.dds")
    os.makedirs(os.path.dirname(dest), exist_ok=True)
    write_dds(dest, mip_chain(np.asarray(icon).astype(np.float32) / 255.0))
    print(f"wrote {dest}")
    return icon


def compose_provisions(name, good, out=None, main_scale=PROVISIONS_SCALE):
    """The good the building converts in the top left, with the food apple in the bottom right."""
    main = goods_icon(good)
    size = main.width
    icon = Image.new("RGBA", main.size, (0, 0, 0, 0))
    s = round(size * main_scale)
    icon.alpha_composite(main.resize((s, s), Image.LANCZOS), (0, 0))
    a = round(size * APPLE_SCALE)
    with_shadow(icon, food_apple().resize((a, a), Image.LANCZOS), (size - a, size - a))
    return save_icon(icon, name, out)


def compose_on_building(name, base, good, out=None):
    """A vanilla building's art at the top, the good in the bottom left and the food apple level with it in the bottom right."""
    art = clean_alpha(Image.open(os.path.join(VANILLA, "buildings", f"{base}.dds")))
    size = art.width
    icon = Image.new("RGBA", art.size, (0, 0, 0, 0))
    s = round(size * PROVISIONS_SCALE)
    icon.alpha_composite(art.resize((s, s), Image.LANCZOS), ((size - s) // 2, 0))
    t = round(size * INPUT_SCALE)
    good_part = goods_icon(good).resize((t, t), Image.LANCZOS)
    with_shadow(icon, good_part, (0, size - t))
    _, top, _, bottom = good_part.getchannel("A").getbbox()
    a = round(size * APPLE_SCALE)
    place_level(icon, food_apple().resize((a, a), Image.LANCZOS), size - a, size - t + (top + bottom) / 2)
    return save_icon(icon, name, out)

CORNER_APPLE_SCALE = 0.375


def compose_apple_corner(name, image, out=None):
    """Other art at full size, with the food apple in the top right. The provisions import and export markets
    use vanilla's flat import_market and export_market art."""
    art = clean_alpha(Image.open(find_image(image)))
    icon = Image.new("RGBA", art.size, (0, 0, 0, 0))
    icon.alpha_composite(art)
    a = round(art.width * CORNER_APPLE_SCALE)
    with_shadow(icon, food_apple().resize((a, a), Image.LANCZOS), (art.width - a, 0))
    return save_icon(icon, name, out)


CORNER_IMAGE_SCALE = 0.45


def visible_part(image, width):
    """The art without its empty border and faint glow, so sources with different margins come out the same size."""
    art = Image.open(find_image(image)).convert("RGBA")
    art = art.crop(art.getchannel("A").point(lambda a: 255 if a > 200 else 0).getbbox())
    return art.resize((width, round(art.height * width / art.width)), Image.LANCZOS)


def compose_corner_image(name, image, corner, out=None):
    """The art at the tier icons' scale in the top left, with another icon in the bottom right."""
    icon = Image.new("RGBA", (ICON_SIZE, ICON_SIZE), (0, 0, 0, 0))
    icon.alpha_composite(visible_part(image, round(ICON_SIZE * GOODS_SCALE)), (0, 0))
    part = visible_part(corner, round(ICON_SIZE * CORNER_IMAGE_SCALE))
    with_shadow(icon, part, (ICON_SIZE - part.width, ICON_SIZE - part.height))
    return save_icon(icon, name, out)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--extract-bars", action="store_true", help="rebuild assets/bars_*.png from vanilla")
    ap.add_argument("--name", help="building key, e.g. ropewalk")
    ap.add_argument("--good", help="goods key whose icon to use, e.g. rope")
    ap.add_argument("--image", help="art for a tier icon instead of a goods icon: a file path or an icon name, e.g. RGO_building_stone")
    ap.add_argument("--tier", type=int, choices=(1, 2, 3, 4), default=1)
    ap.add_argument("--provisions-input", metavar="GOOD", help="provisions converter icon: the good it converts, e.g. fish, or a file path to other art")
    ap.add_argument("--main-scale", type=float, default=PROVISIONS_SCALE, help="with --provisions-input: size of the good, as a share of the icon (default 0.85)")
    ap.add_argument("--base-building", metavar="BUILDING", help="with --provisions-input: put this vanilla building's art on top, e.g. windmill")
    ap.add_argument("--apple-corner", metavar="IMAGE", help="this art at full size with the food apple in the top right, e.g. export_market")
    ap.add_argument("--corner-image", metavar="IMAGE", help="with --image: put this icon in the bottom right in place of the tier bars, e.g. resources/gold.dds")
    ap.add_argument("--out", help="write the DDS here instead of the mod buildings folder")
    ap.add_argument("--preview", help="also write a PNG preview on a dark field to this path")
    args = ap.parse_args()
    if args.extract_bars:
        extract_bars()
    if args.name:
        if args.apple_corner:
            icon = compose_apple_corner(args.name, args.apple_corner, args.out)
        elif args.provisions_input and args.base_building:
            icon = compose_on_building(args.name, args.base_building, args.provisions_input, args.out)
        elif args.provisions_input:
            icon = compose_provisions(args.name, args.provisions_input, args.out, args.main_scale)
        elif args.image and args.corner_image:
            icon = compose_corner_image(args.name, args.image, args.corner_image, args.out)
        elif args.good or args.image:
            icon = compose(args.name, args.good, args.tier, args.out, args.image)
        else:
            ap.error("--good, --image or --provisions-input is required with --name")
        if args.preview:
            bg = Image.new("RGBA", icon.size, (40, 40, 40, 255)); bg.alpha_composite(icon); bg.save(args.preview)


if __name__ == "__main__":
    main()
