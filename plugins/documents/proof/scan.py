import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

folder = Path(sys.argv[1])
chance = np.random.default_rng(7)


def drawn(name):
    return Image.open(folder / f"{name}.png").convert("L")


def paper(image, ink=35, white=240, noise=6, blur=0.6):
    values = np.asarray(image.filter(ImageFilter.GaussianBlur(blur)), dtype=np.float32) / 255
    values = ink + values * (white - ink) + chance.normal(0, noise, values.shape)
    return Image.fromarray(values.clip(0, 255).astype(np.uint8))


def crooked(image, angle):
    return image.rotate(angle, resample=Image.BICUBIC, fillcolor=255)


def photo(image):
    width, height = image.size
    corners = [(0.05, 0.04), (0.93, 0.07), (0.98, 0.95), (0.02, 0.97)]
    source = [(0, 0), (width, 0), (width, height), (0, height)]
    rows, goal = [], []
    for (x, y), (u, v) in zip(((cx * width, cy * height) for cx, cy in corners), source):
        rows += [[x, y, 1, 0, 0, 0, -u * x, -u * y], [0, 0, 0, x, y, 1, -v * x, -v * y]]
        goal += [u, v]
    turned = image.transform(image.size, Image.PERSPECTIVE, np.linalg.solve(rows, goal), Image.BICUBIC, fillcolor=110)
    across, down = np.meshgrid(np.linspace(0, 1, width), np.linspace(0, 1, height))
    light = 0.95 - 0.42 * across * down - 0.18 * (1 - down)
    values = np.asarray(turned.filter(ImageFilter.GaussianBlur(1.0)), dtype=np.float32)
    values = (25 + values * 0.88) * light + chance.normal(0, 7, values.shape)
    return Image.fromarray(values.clip(0, 255).astype(np.uint8))


FIRST = {
    "letter-de-300": ("letter-de", lambda: paper(drawn("letter-de-300"))),
    "letter-en-300": ("letter-en", lambda: paper(drawn("letter-en-300"))),
    "letter-de-200": ("letter-de", lambda: paper(drawn("letter-de-200"))),
    "letter-en-200": ("letter-en", lambda: paper(drawn("letter-en-200"))),
    "invoice-de-300": ("invoice-de", lambda: paper(drawn("invoice-de-300"))),
    "invoice-en-200": ("invoice-en", lambda: paper(drawn("invoice-en-200"))),
    "crooked-de-300": ("letter-de", lambda: paper(crooked(drawn("letter-de-300"), 2.6))),
    "crooked-invoice-200": ("invoice-de", lambda: paper(crooked(drawn("invoice-de-200"), -1.8))),
    "grey-de-200": ("letter-de", lambda: paper(drawn("letter-de-200"), 95, 185, 13, 0.9)),
    "small-de-300": ("small-de", lambda: paper(drawn("small-de-300"))),
    "small-de-200": ("small-de", lambda: paper(drawn("small-de-200"))),
    "photo-de": ("letter-de", lambda: photo(drawn("letter-de-300"))),
}

FRESH = {
    "tax-de-300": ("tax-de", lambda: paper(drawn("tax-de-300"))),
    "tax-de-200": ("tax-de", lambda: paper(crooked(drawn("tax-de-200"), -3.1))),
    "phone-de-300": ("phone-de", lambda: paper(drawn("phone-de-300"))),
    "phone-de-200": ("phone-de", lambda: paper(drawn("phone-de-200"), 80, 200, 11, 0.8)),
    "rent-de-300": ("rent-de", lambda: paper(crooked(drawn("rent-de-300"), 1.3))),
    "rent-de-200": ("rent-de", lambda: paper(drawn("rent-de-200"))),
    "school-en-300": ("school-en", lambda: photo(drawn("school-en-300"))),
    "school-en-200": ("school-en", lambda: paper(drawn("school-en-200"), 60, 215, 9, 0.7)),
}
LOOKS = [
    lambda page: paper(page),
    lambda page: paper(page, 80, 200, 11, 0.8),
    lambda page: paper(crooked(page, 1.4), 60, 210, 9, 0.7),
    lambda page: paper(page, 95, 185, 13, 0.9),
    lambda page: paper(crooked(page, -2.2), 40, 235, 7, 0.6),
    lambda page: photo(page),
]


def bills():
    made = {}
    for at, name in enumerate(f"{start}{number:02}" for start in ("tuned", "kept") for number in range(12)):
        for dots in (200, 300):
            look = LOOKS[(at * 5 + at // 6 + dots // 100) % len(LOOKS)]
            made[f"{name}-{dots}"] = (name, lambda page=f"{name}-{dots}", look=look: look(drawn(page)))
    return made


SETS = {"fresh": lambda: FRESH, "bills": bills}
MADE = SETS.get(sys.argv[2] if len(sys.argv) > 2 else "", lambda: FIRST)()

for name, (text, make) in MADE.items():
    image = make()
    dots = 200 if name.endswith("200") else 300
    image.save(folder / f"{name}.jpg", quality=72, dpi=(dots, dots))
    image.save(folder / f"{name}.pgm")
    print(name, image.size, (folder / f"{name}.jpg").stat().st_size)
(folder / "pages.json").write_text(json.dumps({name: text for name, (text, _) in MADE.items()}))
