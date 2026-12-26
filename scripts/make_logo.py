# Genera il logo di CopyFast dal tema "Moderno" (icona allegata: piastrella
# scura #171C27, foglio bianco con angolo piegato, freccia arancione) e gli
# asset per la GUI e per l'icona di Windows.
# Uso: python scripts/make_logo.py
# Richiede: Pillow (PIL)
#
# Sorgente del disegno: CopyFast-icon.png (1024x1024) allegata al progetto.
# Se il file manca, il marchio viene ridisegnato con la stessa geometria.

import os
from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSETS = os.path.join(ROOT, "assets")
os.makedirs(ASSETS, exist_ok=True)

BG = (0x17, 0x1C, 0x27, 255)
SHEET = (0xF8, 0xFA, 0xFC, 255)
SHEET_EDGE = (0xD8, 0xDE, 0xE8, 255)
FOLD = (0xDC, 0xE3, 0xED, 255)
LINES = (0xAA, 0xB5, 0xC6, 255)
ORANGE_TOP = (0xFF, 0xB2, 0x1A, 255)
ORANGE_BOT = (0xF4, 0x51, 0x0B, 255)
ORANGE = (0xF4, 0x6A, 0x12, 255)
ORANGE_DARK = (0xE2, 0x55, 0x0C, 255)
ORANGE_EDGE = (0xFF, 0x8A, 0x13, 255)


def _vgrad(size, top, bot):
    """Rettangolo con gradiente verticale (usato solo dentro la freccia)."""
    w, h = size
    g = Image.new("RGBA", (1, h))
    for y in range(h):
        t = y / max(1, h - 1)
        g.putpixel((0, y), tuple(int(top[i] + (bot[i] - top[i]) * t) for i in range(4)))
    return g.resize((w, h))


def mark(size):
    """Disegna l'icona (piastrella + foglio + freccia) a size x size."""
    S = 1024
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    # piastrella scura arrotondata
    d.rounded_rectangle([0, 0, S - 1, S - 1], radius=232, fill=BG)
    # ombra morbida sotto il foglio
    sh = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(sh).rounded_rectangle([262, 196, 690, 790], radius=70, fill=(0, 0, 0, 110))
    sh = sh.filter(ImageFilter.GaussianBlur(22))
    img.alpha_composite(sh)
    d = ImageDraw.Draw(img)
    # foglio con angolo piegato in alto a destra
    x0, y0, x1, y1, fold, r = 275, 197, 676, 764, 112, 46
    d.rounded_rectangle([x0, y0, x1 - fold + 10, y1], radius=r, fill=SHEET)
    d.rounded_rectangle([x0, y0 + fold // 2, x1, y1], radius=r, fill=SHEET)
    d.rectangle([x1 - fold, y0, x1, y0 + fold + 6], fill=(0, 0, 0, 0))
    # piega: triangolo chiaro + bordo
    d.polygon([(x1 - fold, y0 - 2), (x1 - fold, y0 + fold - 8), (x1 - 6, y0 + fold - 8)], fill=FOLD)
    d.line([(x0, y0 + r), (x0, y1 - r)], fill=SHEET_EDGE, width=9)
    d.line([(x0 + r, y1), (x1 - fold + 6, y1)], fill=SHEET_EDGE, width=9)
    d.arc([x0, y1 - 2 * r, x0 + 2 * r, y1], 90, 180, fill=SHEET_EDGE, width=9)
    d.line([(x0, y0 + fold // 2), (x0, y0 + r)], fill=SHEET_EDGE, width=9)
    # righe di testo grigie
    d.rounded_rectangle([350, 376, 575, 408], radius=10, fill=LINES)
    d.rounded_rectangle([350, 452, 535, 484], radius=10, fill=LINES)
    # scia arancione a sinistra
    d.rounded_rectangle([124, 543, 262, 583], radius=8, fill=ORANGE)
    d.rounded_rectangle([92, 625, 262, 665], radius=8, fill=ORANGE_DARK)
    # freccia arancione (asta + punta) con gradiente verticale
    arrow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ad = ImageDraw.Draw(arrow)
    pts = [(262, 515), (662, 515), (652, 424), (918, 617), (652, 812), (662, 717), (262, 717)]
    ad.polygon(pts, fill=(255, 255, 255, 255))
    grad = _vgrad((S, S), ORANGE_TOP, ORANGE_BOT)
    grad.putalpha(arrow.split()[3])
    img.alpha_composite(grad)
    d = ImageDraw.Draw(img)
    # riflesso chiaro sull'asta
    d.line([(289, 546), (640, 546)], fill=(255, 205, 110, 200), width=9)
    d.line(pts + [pts[0]], fill=ORANGE_EDGE, width=5)
    if size != S:
        img = img.resize((size, size), Image.LANCZOS)
    return img


def tile(size, radius_ratio=0.215, with_bg=True):
    img = mark(1024)
    if not with_bg:
        return img
    return img.resize((size, size), Image.LANCZOS) if size != 1024 else img


# 1) PNG 256 per GUI, README e icona finestra; dati RGBA grezzi per il binario
logo256 = tile(256)
logo256.save(os.path.join(ASSETS, "logo_256.png"))
with open(os.path.join(ASSETS, "logo_256.rgba"), "wb") as f:
    f.write(logo256.tobytes())

# 2) Marchio trasparente 512 (per documentazione)
mark(512).save(os.path.join(ASSETS, "logo_mark.png"))

# 3) Icona Windows multi-dimensione (.ico)
big = tile(1024)
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
big.save(os.path.join(ASSETS, "logo.ico"), format="ICO", sizes=[(s, s) for s in sizes])

print("Asset generati in", ASSETS)
for name in ("logo_256.png", "logo_256.rgba", "logo_mark.png", "logo.ico"):
    p = os.path.join(ASSETS, name)
    print(f"  {name}: {os.path.getsize(p)} byte")
