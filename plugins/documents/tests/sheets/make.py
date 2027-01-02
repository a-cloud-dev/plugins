import io
import sys
import tempfile
from pathlib import Path

from PIL import Image
from pypdf import PdfReader, PdfWriter
from reportlab import rl_config
from reportlab.lib.pagesizes import A4
from reportlab.lib.utils import ImageReader
from reportlab.pdfgen import canvas

rl_config.useA85 = 0

LETTER = [
    "Stadtwerke Möwenbucht",
    "Frau Käthe Süßmilch",
    "Änderung Ihres Vertrages Nr. 4711-08",
    "Der neue Grundpreis beträgt 11,90 Euro im Monat.",
    "Mit freundlichen Grüßen, Björn Ölmann",
]


def drawn(paint, size=A4):
    out = io.BytesIO()
    sheet = canvas.Canvas(out, pagesize=size, invariant=1)
    paint(sheet)
    sheet.save()
    return out.getvalue()


def text(sheet, lines):
    sheet.setFont("Helvetica", 12)
    for number, line in enumerate(lines):
        sheet.drawString(70, 760 - 24 * number, line)
    sheet.showPage()


def picture(sheet, image, size=A4):
    sheet.setPageSize(size)
    sheet.drawImage(ImageReader(image), 0, 0, *size)
    sheet.showPage()


def photo(image, size=A4):
    with tempfile.TemporaryDirectory() as folder:
        path = str(Path(folder, "photo.jpg"))
        image.save(path, "JPEG", quality=20)
        return drawn(lambda sheet: (sheet.drawImage(path, 0, 0, *size), sheet.showPage()), size)


def turned(pdf):
    writer = PdfWriter()
    page = PdfReader(io.BytesIO(pdf)).pages[0]
    page.rotate(90)
    writer.add_page(page)
    return written(writer)


def locked(pdf):
    writer = PdfWriter(clone_from=io.BytesIO(pdf))
    writer.encrypt("geheim", algorithm="AES-128")
    return written(writer)


def written(writer):
    out = io.BytesIO()
    writer.write(out)
    return out.getvalue()


def tinted(fax):
    paper = Image.new("RGB", fax.size, (250, 240, 215))
    paper.paste((90, 20, 60), mask=fax.convert("L").point(lambda dot: 255 - dot))
    return paper


def french(letter, folder):
    grey = Image.open(letter).convert("L")
    grey.point(lambda dot: 255 if dot > 150 else 0).convert("1").save(Path(folder, "french.pdf"), resolution=200)


def main(scan, folder, letter):
    french(letter, folder)
    grey = Image.open(scan).convert("L")
    fax = grey.point(lambda dot: 255 if dot > 150 else 0).convert("1")
    colour = Image.merge("RGB", (grey, grey, grey.point(lambda dot: dot * 9 // 10)))
    letter = drawn(lambda sheet: (text(sheet, LETTER), text(sheet, ["Seite zwei nennt den Zählerstand 20815 und sonst nichts."])))
    sheets = {
        "letter": letter,
        "locked": locked(letter),
        "fax": drawn(lambda sheet: picture(sheet, fax)),
        "colour": photo(colour),
        "kept": drawn(lambda sheet: picture(sheet, tinted(fax))),
        "lying": turned(photo(colour.rotate(90, expand=True), A4[::-1])),
        "turned": turned(drawn(lambda sheet: picture(sheet, fax.rotate(90, expand=True), A4[::-1]), A4[::-1])),
        "mixed": drawn(lambda sheet: (text(sheet, LETTER), picture(sheet, fax))),
        "empty": drawn(lambda sheet: sheet.showPage()),
    }
    for name, content in sheets.items():
        Path(folder, f"{name}.pdf").write_bytes(content)


main(*sys.argv[1:])
