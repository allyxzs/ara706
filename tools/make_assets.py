#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) desenhando a rampa do
prédio público com os valores reais da demo do ARA 706 (lidos da saída do
binário): o símbolo de acessibilidade sobe a rampa quadro a quadro, as
placas táteis de severidade acendem e o score fecha a cena."""
import math
import pathlib
import re
import subprocess

from PIL import Image, ImageDraw, ImageFont

RAIZ = pathlib.Path(__file__).resolve().parent.parent
W, H = 820, 460

CEU = (168, 198, 220)
CEU_CLARO = (217, 230, 238)
FACHADA = (207, 198, 174)
FACHADA_LINHA = (194, 183, 156)
JANELA = (125, 139, 150)
PORTA = (61, 90, 69)
RAMPA = (168, 159, 141)
RAMPA_ESCURA = (143, 132, 108)
TATIL = (227, 181, 5)
CORRIMAO = (51, 86, 110)
PLACA = (253, 250, 242)
TINTA = (36, 56, 43)
CRITICA = (179, 57, 46)
ALTA = (217, 123, 41)
MEDIA = (201, 162, 39)
BAIXA = (91, 122, 153)


def fonte(tamanho, negrito=False):
    nome = "DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf"
    caminho = f"/usr/share/fonts/truetype/dejavu/{nome}"
    if pathlib.Path(caminho).exists():
        return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def valores_demo():
    saida = subprocess.run(
        [str(RAIZ / "bin" / "ara706"), "demo"],
        capture_output=True, text=True, check=True,
    ).stdout
    score = int(re.search(r"Score: (\d+)/100", saida).group(1))
    m = re.search(r"Problemas: (\d+) \((\d+) críticas, (\d+) altas, (\d+) médias, (\d+)", saida)
    total, criticas, altas, medias, baixas = (int(x) for x in m.groups())
    contrastes = re.findall(r"(#\w{6}) sobre (#\w{6}) = ([\d,]+):1 \(AA (\w+)", saida)
    return score, total, [criticas, altas, medias, baixas], contrastes


def ponto_rampa(t):
    """Ponto sobre a superfície da rampa (t de 0 a 1, da rua até a porta)."""
    return (60 + t * 560, 398 - t * 92)


def desenhar_cadeira(d, cx, cy, escala=1.0):
    """Pictograma de acessibilidade subindo a rampa (azul, como a placa)."""
    cor = (30, 90, 160)
    r = 17 * escala
    # roda grande
    d.ellipse([cx - r, cy - r, cx + r, cy + r], outline=cor, width=max(3, int(5 * escala)))
    # rodinha da frente
    d.ellipse([cx + 16 * escala, cy + 8 * escala, cx + 26 * escala, cy + 18 * escala],
              outline=cor, width=max(2, int(4 * escala)))
    # corpo: costas, assento e perna
    d.line([(cx - 6 * escala, cy - 34 * escala), (cx - 4 * escala, cy - 12 * escala)],
           fill=cor, width=max(3, int(6 * escala)))
    d.line([(cx - 4 * escala, cy - 12 * escala), (cx + 16 * escala, cy - 12 * escala),
            (cx + 22 * escala, cy + 6 * escala)], fill=cor, width=max(3, int(6 * escala)))
    # braço até a roda
    d.line([(cx - 5 * escala, cy - 26 * escala), (cx + 8 * escala, cy - 8 * escala)],
           fill=cor, width=max(3, int(5 * escala)))
    # cabeça
    hr = 8 * escala
    d.ellipse([cx - 13 * escala, cy - 52 * escala, cx - 13 * escala + 2 * hr,
               cy - 52 * escala + 2 * hr], fill=cor)


def cena(quadro, total_quadros, score, total, severidades, contrastes):
    img = Image.new("RGB", (W, H), CEU_CLARO)
    d = ImageDraw.Draw(img)
    for y in range(330):
        t = y / 330
        d.line([(0, y), (W, y)], fill=tuple(
            int(CEU[i] + (CEU_CLARO[i] - CEU[i]) * t) for i in range(3)))
    d.rectangle([0, 330, W, H], fill=(179, 165, 131))
    # fachada
    d.rectangle([560, 26, 820, 430], fill=FACHADA, outline=(138, 127, 99), width=3)
    for linha in range(8):
        y = 26 + linha * 50
        d.line([(560, y), (820, y)], fill=FACHADA_LINHA, width=2)
    for linha in range(4):
        for coluna in range(3):
            x, y = 588 + coluna * 72, 52 + linha * 76
            d.rectangle([x, y, x + 48, y + 56], fill=JANELA, outline=(93, 106, 115), width=3)
    # porta + placa
    d.rectangle([648, 300, 722, 430], fill=PORTA, outline=TINTA, width=3)
    d.ellipse([706, 360, 716, 370], fill=TATIL)
    d.rectangle([638, 258, 732, 292], fill=PLACA, outline=CORRIMAO, width=2)
    d.text((685, 266), "ENTRADA", font=fonte(13, True), fill=CORRIMAO, anchor="ma")
    d.text((685, 280), "ACESSÍVEL", font=fonte(11, True), fill=CORRIMAO, anchor="ma")
    # rampa
    d.polygon([(20, 372), (648, 272), (648, 430), (20, 430)],
              fill=RAMPA, outline=RAMPA_ESCURA)
    for i in range(10):
        t = i / 9
        x = 70 + t * 540
        d.line([(x, 366 - t * 92), (x, 430)], fill=RAMPA_ESCURA, width=2)
    # piso tátil
    for i in range(24):
        t = i / 23
        x, y = ponto_rampa(t)
        d.ellipse([x - 5, y - 3, x + 5, y + 7], fill=TATIL, outline=(169, 131, 0))
    # corrimão duplo + montantes
    for desloc, largura in ((86, 8), (56, 6)):
        d.line([(30, 398 - desloc), (648, 306 - desloc)], fill=CORRIMAO, width=largura)
    for i in range(7):
        t = i / 6
        x = 50 + t * 575
        topo = 310 - t * 88
        d.line([(x, topo), (x, topo + 88)], fill=CORRIMAO, width=5)
    # letreiro
    d.rounded_rectangle([30, 26, 500, 118], radius=10, fill=PLACA, outline=CORRIMAO, width=3)
    d.text((52, 40), "ARA 706", font=fonte(15, True), fill=CORRIMAO)
    d.text((52, 60), "Auditor de Acessibilidade", font=fonte(28, True), fill=TINTA)
    d.text((52, 94), "WCAG página por página — cada problema é um degrau",
           font=fonte(14), fill=(80, 95, 85))
    # cadeira subindo conforme o quadro
    progresso = quadro / max(1, total_quadros - 1)
    cx, cy = ponto_rampa(0.06 + progresso * 0.82)
    desenhar_cadeira(d, cx, cy - 16, 1.0)
    # placas de severidade acendendo em sequência
    rotulos = [("críticas", CRITICA), ("altas", ALTA), ("médias", MEDIA), ("baixas", BAIXA)]
    for i, ((rotulo, cor), valor) in enumerate(zip(rotulos, severidades)):
        x = 34 + i * 118
        acesa = progresso * 4 > i
        fundo = cor if acesa else (210, 202, 182)
        d.rounded_rectangle([x, 138, x + 104, 196], radius=8, fill=fundo,
                            outline=(74, 66, 50), width=2)
        # pontinhos táteis da placa
        for p in range(6):
            px, py = x + 14 + (p % 2) * 14, 148 + (p // 2) * 14
            d.ellipse([px, py, px + 8, py + 8], fill=PLACA if acesa else (170, 160, 140))
        d.text((x + 66, 146), str(valor), font=fonte(30, True),
               fill=PLACA if acesa else (120, 110, 92), anchor="ma")
        d.text((x + 52, 200), rotulo, font=fonte(14, True), fill=TINTA, anchor="ma")
    # score na placa do corrimão (aparece no fim)
    if progresso > 0.55:
        d.rounded_rectangle([34, 232, 196, 300], radius=10, fill=CORRIMAO,
                            outline=PLACA, width=3)
        d.text((115, 240), "SCORE", font=fonte(13, True), fill=PLACA, anchor="ma")
        d.text((115, 256), f"{score}/100", font=fonte(34, True), fill=PLACA, anchor="ma")
        d.rounded_rectangle([206, 238, 520, 296], radius=8, fill=PLACA,
                            outline=(138, 127, 99), width=2)
        d.text((222, 246), f"{total} problemas na página da demo",
               font=fonte(17, True), fill=TINTA)
        d.text((222, 270), "rampa interditada — críticas primeiro",
               font=fonte(15), fill=(90, 80, 60))
    # régua de contraste no rodapé
    d.text((30, 436), "contrastes:", font=fonte(14, True), fill=TINTA)
    for i, (fg, _bg, razao, veredito) in enumerate(contrastes):
        x = 132 + i * 228
        cor = tuple(int(fg[j:j + 2], 16) for j in (1, 3, 5))
        d.rectangle([x, 434, x + 28, 452], fill=cor, outline=(74, 66, 50))
        ok = veredito == "passa"
        d.text((x + 36, 436), f"{fg} {razao}:1 {'passa' if ok else 'reprova'}",
               font=fonte(13, True), fill=(46, 125, 70) if ok else CRITICA)
    return img


def main():
    score, total, severidades, contrastes = valores_demo()
    quadros = 12
    imagens = [cena(i, quadros, score, total, severidades, contrastes)
               for i in range(quadros)]
    imagens[-1].save(RAIZ / "assets" / "print.png")
    imagens[0].save(
        RAIZ / "assets" / "demo.gif",
        save_all=True, append_images=imagens[1:],
        duration=420, loop=0,
    )
    print(f"print.png e demo.gif ({quadros} quadros) gerados — "
          f"score {score}, {total} problemas {severidades}")


if __name__ == "__main__":
    main()
