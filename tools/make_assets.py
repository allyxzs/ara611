#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) — caixa de correio ARA 611."""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
FONTE = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
FONTE_R = "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"


def f(caminho, tamanho):
    return ImageFont.truetype(caminho, tamanho)


CARTAS = [
    ("entregar", (192, 57, 43), "07:35 sms · banco — código ••••3920"),
    ("agrupar", (230, 126, 34), "08:15 email · newsletter — limite 3/hora"),
    ("digest", (183, 149, 11), "07:25 app · loja — promoção (resumo)"),
    ("adiar", (46, 95, 122), "23:10 chat · amigo — silêncio até 07:00"),
    ("silenciar", (93, 109, 126), "07:40 sms · banco — duplicada"),
]


def cena(quadro=0):
    img = Image.new("RGB", (820, 460), (191, 224, 234))
    d = ImageDraw.Draw(img)
    d.rectangle([0, 330, 820, 460], fill=(143, 191, 127))
    d.ellipse([690, 30, 770, 110], fill=(249, 231, 159), outline=(241, 196, 15), width=4)
    for k in range(8):  # raios do sol girando: cada quadro é único
        a = math.radians(quadro * 15 + k * 45)
        d.line([730 + 48 * math.cos(a), 70 + 48 * math.sin(a),
                730 + 60 * math.cos(a), 70 + 60 * math.sin(a)], fill=(241, 196, 15), width=4)
    nuvem = 520 + quadro * 7
    d.ellipse([nuvem, 36, nuvem + 90, 70], fill=(255, 255, 255))
    d.text((38, 44), "ARA 611 · Caixa de Correio Inteligente",
           font=f(FONTE, 29), fill=(123, 36, 28))
    d.text((38, 84), "16 avisos avaliados: entregar 8 · agrupar 3 · resumo 2 · adiar 2 · silenciar 1",
           font=f(FONTE_R, 16), fill=(78, 52, 46))
    # poste + caixa
    d.rectangle([168, 330, 196, 440], fill=(78, 52, 46))
    d.rounded_rectangle([62, 140, 302, 336], 70, fill=(192, 57, 43), outline=(100, 30, 22), width=5)
    d.rectangle([62, 270, 302, 336], fill=(146, 43, 33))
    d.text((182, 186), "CORREIO", font=f(FONTE, 26), fill=(253, 242, 233), anchor="mm")
    d.rounded_rectangle([96, 216, 268, 236], 9, fill=(43, 15, 11))
    d.text((182, 300), "sem spam", font=f(FONTE_R, 18), fill=(253, 242, 233), anchor="mm")
    # bandeirinha levantando
    progresso = min(quadro, 8) / 8
    ang = math.radians(72 - 72 * progresso)
    bx, by = 302, 250
    ex, ey = bx + 105 * math.sin(ang), by - 105 * math.cos(ang)
    d.line([bx, by, ex, ey], fill=(126, 81, 9), width=10)
    d.rectangle([ex, ey, ex + 66, ey + 38], fill=(243, 156, 18), outline=(126, 81, 9), width=4)
    # carta deslizando para a boca
    cx = 430 - min(quadro, 8) * 16
    d.rectangle([cx, 196, cx + 92, 252], fill=(255, 253, 244), outline=(141, 110, 99), width=3)
    d.line([cx, 196, cx + 46, 230, cx + 92, 196], fill=(141, 110, 99), width=3)
    # cartas de decisão
    for i, (acao, cor, texto) in enumerate(CARTAS):
        y = 128 + i * 58
        d.rectangle([452, y, 786, y + 46], fill=(255, 253, 244), outline=(215, 204, 200), width=2)
        d.rectangle([452, y, 462, y + 46], fill=cor)
        d.text((474, y + 12), acao.upper(), font=f(FONTE, 13), fill=cor)
        d.text((474, y + 30), texto, font=f(FONTE_R, 13), fill=(62, 39, 35))
    d.text((38, 436), "silêncio 22:00–07:00 · agrupar em 30 min · segredos mascarados · 127.0.0.1:6110",
           font=f(FONTE_R, 14), fill=(46, 80, 40))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(8).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=150, loop=0)
    print("assets gerados: print.png, demo.gif (12 quadros)")


if __name__ == "__main__":
    main()
