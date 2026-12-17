"""El icono de BodyLink: «BL» en trazos redondos, como el «KF» de K-Fitness (su scripts/icono.py), para leerse también a 16 px.

Genera app/icons (32, 128, 512 y el .ico con todos los tamaños). Uso: python scripts/icono.py
"""

from math import cos, radians, sin
from pathlib import Path

from PIL import Image, ImageDraw

S = 1024
AZUL = (14, 31, 61)
BLANCO = (240, 246, 255)
CORAL = (255, 125, 107)
W = 124
DEST = Path(__file__).resolve().parent.parent / "app" / "icons"


def trazo(d, puntos, color):
    for a, b in zip(puntos, puntos[1:]):
        d.line([a, b], fill=color, width=W)
    for x, y in puntos:
        d.ellipse([x - W / 2, y - W / 2, x + W / 2, y + W / 2], fill=color)


def panza(x, arriba, abajo):
    """Media vuelta hacia la derecha, de `arriba` a `abajo`."""
    r = (abajo - arriba) / 2
    return [(x + r * sin(radians(g)), arriba + r - r * cos(radians(g))) for g in range(0, 181, 3)]


def icono():
    im = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle([20, 20, S - 20, S - 20], radius=230, fill=AZUL)
    arriba, medio, abajo = 300, 504, 724
    trazo(d, [(205, arriba), (205, abajo)], BLANCO)
    trazo(d, [(205, arriba), *panza(335, arriba, medio), (205, medio)], BLANCO)
    trazo(d, [(205, medio), *panza(350, medio, abajo), (205, abajo)], BLANCO)
    trazo(d, [(645, arriba), (645, abajo), (835, abajo)], CORAL)
    return im


def main():
    im = icono()
    for n, z in (("32x32.png", 32), ("128x128.png", 128), ("icon.png", 512)):
        im.resize((z, z), Image.LANCZOS).save(DEST / n)
    im.save(DEST / "icon.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (256, 256)])


if __name__ == "__main__":
    main()
