#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) com PIL.

Cena: o quadro de cortiça com as 11 notas da demo alfinetadas e ligadas
por barbante vermelho; a animação acende, um a um, os fios do caminho
Leitura ativa → Zettelkasten → Segundo cérebro → Privacidade local.
Posições na mesma espiral dourada do código Rust.
"""
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
LARG, ALT = 820, 460
SERIF_B = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SANS_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"

NOTAS = ["Caixa de entrada", "Projeto ARA", "Interface-objeto",
         "Privacidade local", "Segundo cérebro", "Zettelkasten",
         "Revisão semanal", "Leitura ativa", "Mapa de barbante",
         "Bolo de fubá", "Ideia de viagem"]
ARESTAS = [(6, 0), (6, 4), (1, 2), (1, 3), (3, 4), (4, 5), (7, 5), (8, 4)]
CAMINHO = [(7, 5), (5, 4), (4, 3)]  # fios acesos na animação


def fonte(caminho, tamanho):
    return ImageFont.truetype(caminho, tamanho)


def posicoes(n):
    pontos = []
    for i in range(n):
        angulo = i * 2.399963
        raio = 0.13 + 0.34 * math.sqrt((i + 0.5) / n)
        x = min(0.93, max(0.07, 0.5 + raio * math.cos(angulo) * 1.25))
        y = min(0.9, max(0.1, 0.5 + raio * math.sin(angulo)))
        pontos.append((70 + x * 680, 96 + y * 320))
    return pontos


def fio(d, p1, p2, cor, largura):
    mx, my = (p1[0] + p2[0]) / 2, (p1[1] + p2[1]) / 2 + 30
    pontos = []
    for k in range(25):
        t = k / 24
        x = (1 - t) ** 2 * p1[0] + 2 * (1 - t) * t * mx + t ** 2 * p2[0]
        y = (1 - t) ** 2 * p1[1] + 2 * (1 - t) * t * my + t ** 2 * p2[1]
        pontos.append((x, y))
    d.line(pontos, fill=cor, width=largura)


def cena(acesos: int, pulso: int = 0) -> Image.Image:
    img = Image.new("RGB", (LARG, ALT), (93, 70, 48))
    d = ImageDraw.Draw(img)
    d.text((28, 14), "ARA 548 — Segundo Cérebro", font=fonte(SERIF_B, 26),
           fill=(255, 243, 214))
    d.text((28, 48), "mapa de notas ligadas por barbante · 11 notas · 8 fios · 2 órfãs",
           font=fonte(SANS, 15), fill=(236, 217, 184))
    # quadro de cortiça
    d.rounded_rectangle([24, 82, 796, 440], 6, fill=(217, 174, 124),
                        outline=(138, 90, 43), width=12)
    for x in range(44, 790, 14):
        for y in range(100, 432, 14):
            if (x * 7 + y * 13) % 5 == 0:
                d.ellipse([x, y, x + 2, y + 2], fill=(200, 155, 106))
    pontos = posicoes(len(NOTAS))
    for a, b in ARESTAS:
        fio(d, pontos[a], pontos[b], (176, 0, 32), 2)
    for a, b in CAMINHO[:acesos]:
        fio(d, pontos[a], pontos[b], (74, 20, 140), 5)
    # pulso no alfinete da nota da vez (anima cada quadro do GIF)
    foco = [7, 5, 4, 3][min(acesos, 3)]
    fx, fy = pontos[foco]
    raio = 12 + (pulso % 3) * 5
    d.ellipse([fx - raio, fy - 26 - raio // 2, fx + raio, fy - 26 + raio // 2],
              outline=(255, 213, 79), width=3)
    no_caminho = {7, 5, 4, 3}
    for i, (titulo, (x, y)) in enumerate(zip(NOTAS, pontos)):
        destaque = acesos == len(CAMINHO) and i in no_caminho
        fundo = (255, 205, 210) if destaque else (255, 248, 220)
        d.rectangle([x - 66, y - 24, x + 66, y + 24], fill=fundo,
                    outline=(176, 0, 32) if destaque else (160, 130, 80),
                    width=3 if destaque else 1)
        d.ellipse([x - 7, y - 33, x + 7, y - 19], fill=(176, 0, 32),
                  outline=(120, 0, 20))
        palavras = titulo.split()
        linhas = [" ".join(palavras[:2]), " ".join(palavras[2:])] if len(palavras) > 2 \
            else [titulo]
        for k, linha in enumerate([l for l in linhas if l]):
            d.text((x, y - 12 + k * 16), linha, font=fonte(SANS_B, 11.5),
                   fill=(51, 51, 51), anchor="ma")
    return img


def main():
    assets = RAIZ / "assets"
    assets.mkdir(exist_ok=True)
    cena(3).save(assets / "print.png")
    quadros = [cena(min(3, i // 3), i) for i in range(12)]
    quadros[0].save(assets / "demo.gif", save_all=True, append_images=quadros[1:],
                    duration=200, loop=0)
    print("assets/print.png e assets/demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()
