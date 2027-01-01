import io
import struct
import sys
import zipfile
from pathlib import Path

SOURCE, TARGET = Path(sys.argv[1]), Path(sys.argv[2])
SECTIONS = {"PPLX", "PPLH", "PPLQ", "PPLW", "PPLCH"}


def rows(text):
    for line in text:
        if not line.startswith("#"):
            yield line.rstrip("\n").split("\t")


def zipped(name, inside):
    with zipfile.ZipFile(SOURCE / name).open(inside) as raw:
        yield from rows(io.TextIOWrapper(raw, "utf-8"))


cities = [row for row in zipped("cities15000.zip", "cities15000.txt") if row[7] not in SECTIONS]
regions = {row[0]: row for row in rows((SOURCE / "admin1CodesASCII.txt").open(encoding="utf-8"))}
countries = {row[0]: row for row in rows((SOURCE / "countryInfo.txt").open(encoding="utf-8"))}
wanted = {row[0] for row in cities} | {row[3] for row in regions.values()} | {row[16] for row in countries.values()}

lands = {row[16] for row in countries.values()}
best = {}
for _, place, language, name, preferred, short, slang, historic, *_ in zipped("alternateNamesV2.zip", "alternateNamesV2.txt"):
    if language in ("de", "en") and place in wanted and not slang and not historic:
        rank = (short == "1", preferred == "1") if place in lands else (preferred == "1", short != "1")
        if (language, place) not in best or rank > best[language, place][0]:
            best[language, place] = (rank, name)


def names(place, plain):
    english = best.get(("en", place), (0, plain))[1]
    return english, best.get(("de", place), (0, english))[1]


areas, numbers, table, texts = [], {}, bytearray(), bytearray()
for row in sorted(cities, key=lambda row: int(row[0])):
    key = f"{row[8]}.{row[10]}"
    if key not in numbers:
        country = countries[row[8]]
        region = regions.get(key)
        numbers[key] = len(areas)
        areas.append((*(names(region[3], region[1]) if region else ("", "")), *names(country[16], country[4])))
    radius = min(255, round(int(row[14] or 0) ** 0.5 / 20))
    english, german = names(row[0], row[1])
    text = "\t".join([english, "" if german == english else german, "" if row[1] in (english, german) else row[1]])
    table += struct.pack("<hhHBxI", round(float(row[4]) * 360), round(float(row[5]) * 180), numbers[key], radius, len(texts))
    texts += text.encode() + b"\n"
area = "\n".join("\t".join(line) for line in areas).encode()
TARGET.write_bytes(struct.pack("<II", len(table) // 12, len(area)) + area + bytes(table) + bytes(texts))
print(len(table) // 12, "places", len(areas), "areas", TARGET.stat().st_size, "bytes")
