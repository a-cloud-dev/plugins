import io
import random
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont
from reportlab import rl_config
from reportlab.graphics.barcode import qrencoder
from reportlab.lib.pagesizes import A4
from reportlab.lib.utils import ImageReader
from reportlab.pdfgen import canvas

rl_config.useA85 = 0

DOTS = 200
FINE = 3
LINES = ["Gärtnerei Apfelgrund", "Rechnung Nr. 2025-118", "Datum: 14.03.2025", "Betrag: 84,20 EUR"]


def label(words, wide, high, code):
    dots = DOTS * FINE / 25.4
    out = Image.new("L", (round(wide * dots), round(high * dots)), 255)
    qr = qrencoder.QRCode(1, 0)
    qr.addData(qrencoder.QRAlphaNum(words))
    qr.make()
    many = qr.getModuleCount()
    small = Image.new("L", (many, many), 255)
    small.putdata([0 if qr.isDark(at // many, at % many) else 255 for at in range(many * many)])
    side = round(code * dots)
    out.paste(small.resize((side, side), Image.NEAREST), (round(dots), (out.height - side) // 2))
    font = ImageFont.load_default(round(2.6 * dots))
    ImageDraw.Draw(out).text((side + 2 * dots, out.height // 2), words, 0, font, anchor="lm")
    return out


def scan(words, turn, soft, noise):
    paper = Image.new("L", (round(A4[0] / 72 * DOTS), round(A4[1] / 72 * DOTS)), 255)
    font = ImageFont.load_default(30)
    for number, line in enumerate(LINES):
        ImageDraw.Draw(paper).text((180, 420 + 60 * number), line, 20, font)
    sticker = label(words, 25.4, 10, 8).rotate(turn, expand=True, fillcolor=255)
    paper.paste(sticker.resize((sticker.width // FINE, sticker.height // FINE), Image.LANCZOS), (1100, 90))
    paper = paper.filter(ImageFilter.GaussianBlur(soft))
    chance = random.Random(7)
    paper.putdata([max(0, min(255, round(one * 0.85 + 30 + chance.gauss(0, noise)))) for one in paper.getdata()])
    out = io.BytesIO()
    paper.save(out, "JPEG", quality=35)
    return out


def pdf(picture, written):
    out = io.BytesIO()
    sheet = canvas.Canvas(out, pagesize=A4, invariant=1)
    sheet.drawImage(ImageReader(picture), 0, 0, *A4)
    if written:
        words = sheet.beginText(70, 690)
        words.setTextRenderMode(3)
        words.setFont("Helvetica", 11)
        words.textLines(LINES)
        sheet.drawText(words)
    sheet.showPage()
    sheet.save()
    return out.getvalue()


def main(folder):
    Path(folder, "labelled.pdf").write_bytes(pdf(scan("ASN00012", -4, 0.9, 6), False))
    Path(folder, "labelled-text.pdf").write_bytes(pdf(scan("ASN00305", 90, 0.7, 6), True))


main(*sys.argv[1:])
