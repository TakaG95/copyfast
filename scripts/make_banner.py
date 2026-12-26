# Genera il banner di presentazione docs/banner.png per il README.
# Usa lo stesso tema "Moderno" della GUI (superfici scure, accento arancio).
# Uso: python scripts/make_banner.py
# Richiede: Pillow (PIL) e i font di sistema Segoe UI / Segoe UI Semibold (Windows).

import os
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSETS = os.path.join(ROOT, "assets")
DOCS = os.path.join(ROOT, "docs")
FONTS = os.path.join(os.environ.get("WINDIR", r"C:\Windows"), "Fonts")
os.makedirs(DOCS, exist_ok=True)

S = 2  # sovracampionamento per bordi morbidi
W, H = 1280, 400

BG_TOP = (10, 14, 22)
BG_BOT = (19, 25, 38)
CARD = (27, 34, 48)
CARD_EDGE = (48, 58, 78)
TEXT = (245, 247, 250)
TEXT2 = (167, 176, 191)
MUTED = (110, 122, 142)
ORANGE = (244, 106, 18)
ORANGE_TOP = (255, 182, 147)
ORANGE_LIGHT = (255, 182, 147)


def f(name, size):
    return ImageFont.truetype(os.path.join(FONTS, name), int(size * S))


def vgrad(size, top, bot):
    w, h = size
    g = Image.new("RGB", (1, h))
    for y in range(h):
        t = y / max(1, h - 1)
        g.putpixel((0, y), tuple(int(top[i] + (bot[i] - top[i]) * t) for i in range(3)))
    return g.resize((w, h))


def main():
    img = Image.new("RGB", (W * S, H * S), BG_TOP)
    img.paste(vgrad((W * S, H * S), BG_TOP, BG_BOT), (0, 0))
    d = ImageDraw.Draw(img, "RGBA")

    # Griglia silenziosa di fondo
    for x in range(0, W * S, 40 * S):
        d.line([(x, 0), (x, H * S)], fill=(255, 255, 255, 7), width=max(1, S))
    for y in range(0, H * S, 40 * S):
        d.line([(0, y), (W * S, y)], fill=(255, 255, 255, 7), width=max(1, S))

    # Alone arancio morbido sul logo
    glow = Image.new("RGBA", (W * S, H * S), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.ellipse([20 * S, 40 * S, 420 * S, 440 * S], fill=(244, 106, 18, 46))
    glow = glow.filter(ImageFilter.GaussianBlur(70 * S))
    img.paste(glow, (0, 0), glow)

    # Logo con ombra
    logo = Image.open(os.path.join(ASSETS, "logo_256.png")).convert("RGBA")
    L = 208 * S
    logo = logo.resize((L, L), Image.LANCZOS)
    lx, ly = 72 * S, ((H - 208) // 2) * S
    shadow = Image.new("RGBA", (W * S, H * S), (0, 0, 0, 0))
    sd = ImageDraw.Draw(shadow)
    sd.rounded_rectangle([lx - 4 * S, ly + 10 * S, lx + L + 4 * S, ly + L + 18 * S], radius=40 * S, fill=(0, 0, 0, 150))
    shadow = shadow.filter(ImageFilter.GaussianBlur(16 * S))
    img.paste(shadow, (0, 0), shadow)
    img.paste(logo, (lx, ly), logo)

    x0 = 322 * S

    # Titolo: "Copy" bianco + "Fast" con gradiente arancio
    title_font = f("segoeuib.ttf", 86)
    d = ImageDraw.Draw(img, "RGBA")
    d.text((x0, 60 * S), "Copy", font=title_font, fill=TEXT)
    w_copy = d.textlength("Copy", font=title_font)
    fast_font = title_font
    mask = Image.new("L", (W * S, H * S), 0)
    md = ImageDraw.Draw(mask)
    md.text((x0 + w_copy, 60 * S), "Fast", font=fast_font, fill=255)
    grad = vgrad((W * S, H * S), ORANGE_TOP, ORANGE)
    img.paste(grad, (0, 0), mask)
    w_title = w_copy + d.textlength("Fast", font=fast_font)
    # Sottolineatura arancio corta
    d = ImageDraw.Draw(img, "RGBA")
    d.rounded_rectangle([x0 + 2 * S, 172 * S, x0 + 92 * S, 177 * S], radius=3 * S, fill=ORANGE)

    # Sottotitolo
    d.text((x0, 190 * S), "Copia e sposta file veloce e sicuro per Windows x64", font=f("segoeui.ttf", 26), fill=TEXT2)

    # Chip delle funzioni principali
    chips = ["GUI + CLI", "Portable · un solo exe", "Verifica BLAKE3 / xxHash3", "Ripresa automatica"]
    cf = f("seguisb.ttf", 17)
    cx, cy, ch = x0, 262 * S, 44 * S
    for label in chips:
        tw = d.textlength(label, font=cf)
        cw = int(tw + 46 * S)
        d.rounded_rectangle([cx, cy, cx + cw, cy + ch], radius=ch // 2, fill=(*CARD, 235), outline=(*CARD_EDGE, 255), width=max(1, S))
        d.ellipse([cx + 16 * S, cy + ch // 2 - 4 * S, cx + 16 * S + 8 * S, cy + ch // 2 + 4 * S], fill=ORANGE_LIGHT)
        d.text((cx + 32 * S, cy + (ch - 17 * S) // 2 - 2 * S), label, font=cf, fill=TEXT)
        cx += cw + 12 * S

    # Firma in basso a destra
    d.text((340 * S, 338 * S), "TakaDev  ·  v1.0.0  ·  licenza d'uso personale libero", font=f("consola.ttf", 15), fill=MUTED)

    out = img.resize((W, H), Image.LANCZOS)
    path = os.path.join(DOCS, "banner.png")
    out.save(path, optimize=True)
    print("Scritto", path, out.size)


if __name__ == "__main__":
    main()
