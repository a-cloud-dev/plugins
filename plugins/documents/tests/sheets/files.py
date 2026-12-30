import subprocess
import sys
import tempfile
from datetime import date
from pathlib import Path

import docx
import openpyxl
import pptx
from docx.enum.text import WD_BREAK
from PIL import Image, ImageDraw, ImageFont
from pptx.util import Cm


def drawn():
    image = Image.new("RGB", (400, 600), "white")
    paint = ImageDraw.Draw(image)
    paint.rectangle((40, 40, 159, 99), fill="black")
    paint.rectangle((40, 500, 359, 539), fill=(200, 40, 40))
    return image


def pictures(out):
    image = drawn()
    turned = Image.Exif()
    turned[0x0112] = 6
    image.save(out / "plain.jpg", quality=80)
    image.save(out / "slow.jpg", quality=80, progressive=True)
    image.rotate(90, expand=True).save(out / "turned.jpg", quality=80, exif=turned)
    image.save(out / "colour.png")
    image.convert("L").save(out / "grey.png")
    image.convert("1", dither=0).save(out / "fax.png")
    image.quantize(4).save(out / "table.png")
    image.convert("L").convert("I;16").point(lambda dot: dot * 257).save(out / "deep.png")
    clear = image.convert("RGBA")
    clear.putdata([(0, 0, 0, 0) if dot[:3] == (255, 255, 255) else dot for dot in clear.getdata()])
    clear.save(out / "clear.png")
    clear.save(out / "clear.webp", lossless=True)
    image.save(out / "plain.webp", quality=80)
    image.convert("L").save(out / "flat.tif")
    image.convert("1", dither=0).save(out / "fax.tif", compression="group4")
    image.save(out / "packed.tif", compression="tiff_lzw", save_all=True, append_images=[image.rotate(180)])


def words(path):
    image = Image.new("L", (1240, 900), 245)
    paint = ImageDraw.Draw(image)
    font = ImageFont.truetype("DejaVuSans.ttf", 30)
    lines = ("Fischerei Nordkante GmbH", "Rechnung Nr. FN-2025-77", "Rechnungsdatum: 04.09.2025", "Räucheraal und Krabben", "Gesamtbetrag 86,40 EUR")
    for number, line in enumerate(lines):
        paint.text((120, 120 + number * 90), line, fill=20, font=font)
    image.save(path, quality=70)


def letter(path):
    file = docx.Document()
    file.sections[0].header.paragraphs[0].text = "Gartenbau Möwenbucht GmbH"
    file.sections[0].footer.paragraphs[0].text = "IBAN DE12 9999 0000 0044 1870 03"
    file.add_paragraph("Rechnung Nr. 2025-114 vom 12.03.2025")
    line = file.add_paragraph("Hecke & Beet, ")
    line.add_run("zwei").bold = True
    line.add_run("mal")
    table = file.add_table(rows=2, cols=2)
    for cell, words in zip((cell for row in table.rows for cell in row.cells), ("Arbeit", "100,00 €", "Gesamtbetrag", "119,00 €")):
        cell.text = words
    file.add_paragraph().add_run().add_break(WD_BREAK.PAGE)
    file.add_paragraph("Zweite Seite")
    file.save(path)


def table(path):
    file = openpyxl.Workbook()
    sheet = file.active
    sheet.title = "Miete 2025"
    sheet.append(["Datum", "Zweck", "Betrag", "Anteil"])
    sheet.append([date(2025, 3, 1), "Miete März", 1234.5, 0.25])
    sheet.append([date(2025, 4, 1), "Nebenkosten", -80, 7])
    for row in (2, 3):
        sheet.cell(row, 3).number_format = '#,##0.00 "€"'
    sheet.cell(2, 4).number_format = "0%"
    file.create_sheet("Leer")
    file.create_sheet("Notizen").append(["Zählerstand", 4711, 0.1 + 0.2])
    file.save(path)


def slides(path):
    file = pptx.Presentation()
    for words in ("Vereinsfest am Hafen", "Kosten und Helfer"):
        slide = file.slides.add_slide(file.slide_layouts[5])
        slide.shapes.title.text = words
    grid = slide.shapes.add_table(1, 2, Cm(2), Cm(6), Cm(10), Cm(2)).table
    grid.cell(0, 0).text, grid.cell(0, 1).text = "Zelt", "350 Euro"
    file.save(path)


def office(out):
    letter(out / "letter.docx")
    table(out / "table.xlsx")
    slides(out / "slides.pptx")
    for name, kind in (("letter.docx", "odt"), ("table.xlsx", "ods"), ("slides.pptx", "odp")):
        with tempfile.TemporaryDirectory() as home:
            subprocess.run(
                ["soffice", f"-env:UserInstallation=file://{home}", "--headless", "--convert-to", kind, "--outdir", out, out / name],
                check=True,
                capture_output=True,
            )


out = Path(sys.argv[1])
out.mkdir(exist_ok=True)
pictures(out)
words(out / "words.jpg")
office(out)
