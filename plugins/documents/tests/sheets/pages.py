import io
import sys
from pathlib import Path

from pypdf import PdfReader, PdfWriter
from pypdf.generic import (
    ArrayObject,
    ByteStringObject,
    DecodedStreamObject,
    DictionaryObject,
    NameObject,
    NumberObject,
    TextStringObject,
)
from reportlab.lib.pagesizes import A4
from reportlab.pdfgen import canvas

WORDS = ["eins Ankerplatz", "zwei Bootssteg", "drei Leuchtturm", "vier Netzflicker"]


def drawn():
    out = io.BytesIO()
    sheet = canvas.Canvas(out, pagesize=A4, invariant=1)
    sheet.setTitle("Hafenbuch (Entwurf) Müller")
    for at, words in enumerate(WORDS):
        sheet.setFont("Helvetica", 14)
        sheet.drawString(70, 760, f"Seite {words}")
        sheet.bookmarkPage(f"p{at}")
        sheet.addOutlineEntry(words, f"p{at}")
        if at in (0, 2):
            sheet.acroForm.textfield(name=f"feld{at}", value=f"Wert{at}", x=70, y=600, width=200, height=24)
        if at == 0:
            sheet.linkAbsolute("weiter", "p2", (70, 700, 200, 720))
        sheet.showPage()
    sheet.save()
    return out.getvalue()


def written(writer):
    out = io.BytesIO()
    writer.write(out)
    return out.getvalue()


def shared(pdf):
    writer = PdfWriter(clone_from=io.BytesIO(pdf))
    tree = writer._pages.get_object()
    for page in writer.pages:
        tree[NameObject("/Resources")] = page["/Resources"]
        tree[NameObject("/MediaBox")] = page["/MediaBox"]
        del page["/Resources"], page["/MediaBox"], page["/Rotate"]
    tree[NameObject("/Rotate")] = NumberObject(90)
    return written(writer)


def closed(pdf, way, **words):
    writer = PdfWriter(clone_from=io.BytesIO(pdf))
    writer.encrypt(algorithm=way, **words)
    return written(writer)


def signed(pdf):
    writer = PdfWriter(clone_from=io.BytesIO(pdf))
    mark = DictionaryObject({
        NameObject("/Type"): NameObject("/Sig"),
        NameObject("/Filter"): NameObject("/Adobe.PPKLite"),
        NameObject("/ByteRange"): ArrayObject([NumberObject(one) for one in (0, 100, 200, 300)]),
        NameObject("/Contents"): ByteStringObject(b"no real signature"),
    })
    field = DictionaryObject({
        NameObject("/FT"): NameObject("/Sig"),
        NameObject("/T"): TextStringObject("Unterschrift"),
        NameObject("/V"): writer._add_object(mark),
    })
    form = writer._root_object["/AcroForm"].get_object()
    form["/Fields"].get_object().append(writer._add_object(field))
    return written(writer)


def stream(writer, data, **entries):
    held = DecodedStreamObject()
    held.set_data(data)
    for name, value in entries.items():
        held[NameObject(f"/{name}")] = value
    return writer._add_object(held)


def enclosed(writer, name, data):
    inner = stream(writer, data, Type=NameObject("/EmbeddedFile"), Subtype=NameObject("/text/xml"))
    return writer._add_object(DictionaryObject({
        NameObject("/Type"): NameObject("/Filespec"),
        NameObject("/F"): TextStringObject(name),
        NameObject("/UF"): TextStringObject(name),
        NameObject("/AFRelationship"): NameObject("/Alternative"),
        NameObject("/EF"): DictionaryObject({NameObject("/F"): inner, NameObject("/UF"): inner}),
    }))


def invoice(pdf):
    writer = PdfWriter(clone_from=io.BytesIO(pdf))
    xml = enclosed(writer, "factur-x.xml", b"<rsm:CrossIndustryInvoice>Seilerei Ankerplatz</rsm:CrossIndustryInvoice>")
    names = DictionaryObject({NameObject("/Names"): ArrayObject([TextStringObject("factur-x.xml"), xml])})
    root = writer._root_object
    root[NameObject("/Names")] = DictionaryObject({NameObject("/EmbeddedFiles"): writer._add_object(names)})
    root[NameObject("/AF")] = ArrayObject([xml])
    clip = DictionaryObject({
        NameObject("/Type"): NameObject("/Annot"),
        NameObject("/Subtype"): NameObject("/FileAttachment"),
        NameObject("/Rect"): ArrayObject([NumberObject(one) for one in (20, 20, 40, 40)]),
        NameObject("/FS"): enclosed(writer, "Maße.txt", b"Lochmass"),
    })
    writer.pages[3][NameObject("/Annots")] = ArrayObject([writer._add_object(clip)])
    return written(writer)


def pictured():
    writer = PdfWriter()
    gray = {
        "Type": NameObject("/XObject"),
        "Subtype": NameObject("/Image"),
        "Width": NumberObject(16),
        "Height": NumberObject(1),
        "BitsPerComponent": NumberObject(8),
        "ColorSpace": NameObject("/DeviceGray"),
    }
    named = DictionaryObject()
    for at, word in enumerate(("Ankerplatz", "Bootssteg", "Leuchtturm", "Netzflicker", "Oelzeug")):
        named[NameObject(f"/Im{at}")] = stream(writer, word.ljust(16).encode(), **gray)
    held = DictionaryObject({NameObject("/XObject"): named})
    box = ArrayObject([NumberObject(one) for one in (0, 0, 200, 200)])
    form = {"Type": NameObject("/XObject"), "Subtype": NameObject("/Form"), "BBox": box}
    named[NameObject("/Fm0")] = stream(writer, b"q 50 0 0 50 0 0 cm /Im2 Do Q", **form)
    named[NameObject("/Fm1")] = stream(writer, b"q /Im3 Do Q", Resources=writer._add_object(held), **form)
    for drawing in (b"/Im0 Do /Fm0\nDo", b"/Im1 Do", b"/Fm1 Do"):
        page = writer.add_blank_page(200, 200)
        page[NameObject("/Resources")] = held
        page[NameObject("/Contents")] = stream(writer, b"q 100 0 0 100 0 0 cm " + drawing + b" Q")
    return written(writer)


def main(folder):
    book = drawn()
    closing = {"user_password": "geheim", "owner_password": "anders"}
    sheets = {
        "book": book,
        "shared": shared(book),
        "signed": signed(book),
        "invoice": invoice(book),
        "pictured": pictured(),
        "guarded": closed(book, "AES-128", user_password="", owner_password="anders"),
        "locked-rc4": closed(book, "RC4-128", **closing),
        "locked-256": closed(book, "AES-256", **closing),
    }
    for name, content in sheets.items():
        Path(folder, f"{name}.pdf").write_bytes(content)


main(*sys.argv[1:])
