import csv
import re

ENDINGS = ("", "e", "em", "en", "er", "es")
MARKED = {
    "alt": "ält", "arg": "ärg", "arm": "ärm", "grob": "gröb", "groß": "größ", "hoch": "höh", "jung": "jüng",
    "kalt": "kält", "klug": "klüg", "krank": "kränk", "kurz": "kürz", "lang": "läng", "nah": "näh", "scharf": "schärf",
    "schwach": "schwäch", "schwarz": "schwärz", "stark": "stärk", "warm": "wärm", "gesund": "gesünd", "dumm": "dümm",
    "rot": "röt", "gut": "bess",
}
GRADED = {"bedeutend", "spannend", "dringend", "wütend", "anstrengend", "überzeugend", "reizend", "umfassend", "glänzend", "aufregend"}
BEST = {"groß": "größt", "hoch": "höchst", "nah": "nächst", "gut": "best"}
STRANGE = ("Affix", "Gebundenes", "Symbol", "Redewendung", "Geflügeltes", "Partikel", "Deklinierte")
NAMED = ("Toponym", "Vorname", "Nachname", "Eigenname")
LONG = re.compile(
    r"(ei|ai|ie|au|äu|eu|ey|f[uü]|m[aä]|str[aä]|gr[oöuü]|bl[oö]|s[uüoöaä]|st[oö]|sp[aä]|fl[oö]|b[uü]|(?<!ge)sch[oö]|kl[oö]|"
    r"fr[aä]|gefä|(?<!^)g[aä]|^[aä]|^[a-zäöü]{2,8}(?<=ab|uf|us|it|in|an|er|eg|or|ch|er)[aä])ß|m(uße$|üßig)|ruß(?!l)"
)
SHORT = re.compile(r"(fl|sch)oß(t|est|en)?$|gäßch|gäßl|elsaß")


def word(text):
    return bool(text) and all(sign.isalpha() or sign in "-'’" for sign in text) and text[0].isalpha() and text[-1].isalpha()


def leaves(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, list):
        for inner in value:
            yield from leaves(inner)
    elif isinstance(value, dict):
        for name, inner in value.items():
            if name != "G":
                yield from leaves(inner)


def nouns(first, second):
    found, named = {}, set()
    for lemma, cases in first.items():
        found.setdefault(lemma, set()).update(form for form in (lemma, *leaves(cases)) if word(form))
    for row in csv.DictReader(second):
        if any(kind in row["pos"] for kind in STRANGE):
            continue
        forms = {form for name, form in row.items() if name and " " in name and form and word(form)}
        forms |= {row["lemma"]} if word(row["lemma"]) else set()
        found.setdefault(row["lemma"], set()).update(forms)
        if any(kind in row["pos"] for kind in NAMED):
            named |= forms
    genitives = {name + "s" for name in named if name[-1] not in "sßxz"}
    return found, named | genitives


def compared(stem):
    if stem in MARKED:
        more = MARKED[stem]
        most = BEST.get(stem) or more + ("est" if more[-1] in "dtsßz" else "st")
    else:
        more = re.sub(r"e([lr])$", r"\1", stem) if re.search(r"(el|[aeu][ue]er)$", stem) else stem.removesuffix("e")
        full = stem.removesuffix("e")
        most = full + ("est" if re.search(r"([dtßsxz]|sch)$", full) and not re.search(r"(isch|end)$", full) else "st")
    return {more + "er" + ending for ending in ENDINGS} | {most + ending for ending in ENDINGS if ending}


def adjectives(source):
    found = set()
    for stem, cases in source.items():
        found |= {form for form in (stem, *leaves(cases)) if word(form)}
        if word(stem) and len(stem) <= 14 and stem.islower() and (not re.search(r"(los|end)$", stem) or stem in GRADED):
            found |= compared(stem)
    return found


def split(value, forms, before):
    if isinstance(value, str):
        forms.update(value.split(" ")[:1])
    elif isinstance(value, dict):
        for inner in value.values():
            split(inner, forms, before)
    elif len(value) == 2 and before and value[1] in before:
        forms |= {value[0], value[1] + value[0]}
    else:
        for inner in value:
            split(inner, forms, before)


def verbs(source):
    found, parts = set(), set()
    for name, table in source.items():
        before = {pair[1] for pair in pairs(table.get("PRÄ", {})) if name.startswith(pair[1])} if table.get("hasPrefix") else set()
        parts |= before
        found |= {name} | {part + "zu" + name[len(part):] for part in before}
        for tense, value in table.items():
            if tense in ("PA1", "PA2"):
                found |= {form + ending for form in leaves(value) for ending in ENDINGS}
            elif tense not in ("INF", "hasPrefix"):
                split(value, found, before)
    return {form for form in found if word(form)}, parts


def pairs(value):
    if isinstance(value, dict):
        for inner in value.values():
            yield from pairs(inner)
    elif isinstance(value, list) and len(value) == 2:
        yield value


def renewed(form):
    lower = form.lower()
    if "ß" not in lower:
        return form
    long = LONG.search(lower) and not (form.islower() and SHORT.search(lower))
    return form if long else form.replace("ß", "ss")


def declined(stems):
    return {compact + ending for stem in stems for compact in (stem if not re.search(r"[ai]bel$|aber$", stem) else stem[:-2] + "l", ) for ending in ENDINGS[1:]} | set(stems)


def conjugated(verbs):
    found = set()
    for verb in verbs:
        stem = verb.removesuffix("en") if verb.endswith("en") else verb.removesuffix("n")
        soft = "e" if re.search(r"([dt]|[bdfgkpt][mn])$", stem) else ""
        second = "" if re.search(r"[sßxz]$", stem) else "s"
        done = stem + soft + "t"
        if not re.search(r"ier$", stem) and not re.match(r"(be|ent|er|ver|zer|miss|ob)", stem):
            done = "ge" + done
        found |= {verb, stem + "e", stem + soft + second + "t", stem + soft + "t", stem + "est", stem + "et"}
        found |= {stem + soft + "te" + ending for ending in ("", "n", "st", "t")}
        found |= {form + ending for form in (verb + "d", done) for ending in ENDINGS}
        if stem.endswith("ier"):
            found |= {stem[:1].upper() + stem[1:] + "ung", stem[:1].upper() + stem[1:] + "ungen"}
    return found
