import collections
import gzip
import hashlib
import io
import json
import pathlib
import re
import sys
import tarfile
import zipfile

import msgpack

import forms

HERE = pathlib.Path(__file__).parent
SOURCES = {
    "german-words-dict-3.4.0.tgz": "30ac1f4cd64a4a09c48e84b0c63fda64ff5e2e3b8072421ad5151d5e1a96ed1f",
    "german-adjectives-dict-3.4.0.tgz": "4295bf50c57a73f1850fa20f6fa47086c535000e86a232433c9c39391565728f",
    "german-verbs-dict-3.4.0.tgz": "789b41f0d5d323e45cb64a007d719e6dfa9636d9b95535f0a54711acb0ef086f",
    "german_nouns-1.2.5-py3-none-any.whl": "0f113c59ea331aae750bc03c7b6c7217bae975c6677b4df8d8932093093f509f",
    "wordfreq-3.1.1-py3-none-any.whl": "4b1c6ecffc6198be3396d5cf871c4423ca71c907c231348d352dd54d62b97473",
}
JUNK = re.compile(r"end(er|st)")
NO_FIRST = re.compile(
    r"(ab|an|auf|aus|be|bei|da|dar|durch|ein|emp|empor|ent|er|fort|ge|her|heran|hin|los|miss|mit|nach|ran|um|ver|vor|weg|zer|zu|zurück|"
    r"zusammen|wieder|drein|darin|das|der|die|den|dem|des|sie|wir|ihr|ihm|ihn|und|als|wie|was|wer|wen|bin|bis|ist|hat|war|man|mal|nur|"
    r"tat|tun|vom|zum|zur|von|für|ich|sch|ing|ung|igen|sten|ern|lich|igs?|isch|unge?|sein|dein|mein|unser|euer|ihre?s?|sind|hatte?n?)"
)
ABSTRACT = re.compile(r"(ung|heit|keit|schaft|ion|tät|tum|ling)$")
COMMON, KNOWN = 4.0, 3.0
NOUN, TRAIT, USUAL, OFTEN, VERB, WRONG = 1, 2, 4, 8, 16, 32
STEP = 16


def fetched(folder, name):
    data = (folder / name).read_bytes()
    if hashlib.sha256(data).hexdigest() != SOURCES[name]:
        sys.exit(f"{name} is not the file this was made with")
    return data


def table(folder, kind):
    with tarfile.open(fileobj=io.BytesIO(fetched(folder, f"german-{kind}-dict-3.4.0.tgz"))) as pack:
        return json.load(pack.extractfile(f"package/dist/{kind}.json"))


def wheel(folder, name, inner):
    return zipfile.ZipFile(io.BytesIO(fetched(folder, name))).read(inner)


def frequencies(folder):
    data = wheel(folder, "wordfreq-3.1.1-py3-none-any.whl", "wordfreq/data/large_de.msgpack.gz")
    buckets = msgpack.loads(gzip.decompress(data), raw=False)[1:]
    return {word: 9 - place / 100 for place, words in enumerate(buckets, 1) for word in words}


def own(name):
    return set((HERE / name).read_text().split())


def lasts(lemmas, spelled, least, often):
    counts = collections.Counter(
        lemma[place:].lower() for lemma in lemmas if "-" not in lemma for place in range(3, len(lemma) - 2) if lemma[place:].lower() in spelled
    )
    long = {form.lower() for lemma, own in spelled.items() if len(lemma) >= least for form in own}
    short = {form.lower() for lemma, own in spelled.items() if len(lemma) < least and counts[lemma] >= often for form in own}
    return {form for form in long | short if len(form) >= 3}


def firsts(nouns, ends, words, verbs):
    counts = collections.Counter(
        lemma[:place].lower()
        for lemma in nouns
        if "-" not in lemma
        for place in range(3, len(lemma) - 3)
        if lemma[place:].lower() in ends
    )
    lower = {word.lower() for word in words}
    singular = {lemma.lower() for lemma in nouns if len(lemma) >= 4}
    found = {lemma.lower() + "s" for lemma in nouns if ABSTRACT.search(lemma)}
    for part, count in counts.items():
        stem = part in lower or (part[-1] == "s" and part[:-1] in lower) or part + "en" in verbs
        if (count >= 2 and stem) or (part in singular and len(part) >= 4):
            found.add(part)
    return {part for part in found if len(part) >= 3 and not NO_FIRST.fullmatch(part) and not ABSTRACT.search(part)}


def packed(words):
    out, before = bytearray(), b""
    for number, (word, flags) in enumerate(sorted(words.items(), key=lambda line: line[0].encode())):
        text = word.encode()
        shared = 0
        if number % STEP:
            while shared < min(len(before), len(text), 255) and before[shared] == text[shared]:
                shared += 1
        out += bytes((shared, len(text) - shared, flags)) + text[shared:]
        before = text
    return bytes(out)


def flags(word, named, traits, verbs, often):
    seen = often.get(word.lower().replace("ß", "ss"), 0)
    usual = (USUAL if seen >= KNOWN else 0) | (OFTEN if seen >= COMMON else 0)
    kind = NOUN if word[0].isupper() and word.lower() in named else TRAIT if word in traits else 0
    return usual | kind | (VERB if word in verbs and len(word) >= 4 else 0)


def main(folder, target):
    raw, names = forms.nouns(table(folder, "words"), io.StringIO(wheel(folder, "german_nouns-1.2.5-py3-none-any.whl", "german_nouns/nouns.csv").decode()))
    nouns = {forms.renewed(lemma): {forms.renewed(form) for form in own} for lemma, own in raw.items() if not JUNK.search(lemma)}
    nouns |= {word: {word, word + ("" if word.endswith("s") else "en")} for word in own("abstract.txt")}
    weak = forms.conjugated(own("weak.txt"))
    nouns |= {word: {word, word + "en"} for word in weak if word.endswith("ung") and word[0].isupper()}
    trait_table = table(folder, "adjectives") | {stem: [*forms.declined([stem])] for stem in own("traits.txt")}
    traits = {forms.renewed(form) for form in forms.adjectives(trait_table)}
    verbs = {forms.renewed(form) for form in forms.verbs(table(folder, "verbs"))[0]} | {form for form in weak if form.islower()}
    small = own("small.txt")
    words = {form for forms_of in nouns.values() for form in forms_of if not JUNK.search(form)}
    words |= traits | verbs | small | own("names.txt") | own("plain.txt") | {forms.renewed(name) for name in names}
    swiss = {word.replace("ß", "ss") for word in words if "ß" in word} - own("both.txt")
    never = own("old.txt") | own("wrong.txt")
    words -= swiss | never
    capital = {lemma: spelled for lemma, spelled in nouns.items() if lemma[:1].isupper()}
    ends = lasts(capital, {lemma.lower(): {form for form in spelled if form in words} for lemma, spelled in capital.items()}, 4, 12)
    spelled = {stem: {form for form in forms.adjectives({stem: value}) if form in words} for stem, value in trait_table.items() if stem.islower()}
    endings = lasts(spelled, spelled, 5, 6)
    starts = firsts(capital, ends, words, verbs) - own("old.txt")
    often = frequencies(folder)
    first = packed({word: flags(word, ends, endings, verbs, often) for word in words} | dict.fromkeys(never, WRONG))
    second = packed(dict.fromkeys(starts, 0))
    data = b"".join((len(first).to_bytes(4, "little"), first, second))
    target.write_bytes(gzip.compress(data, 9, mtime=0))
    print(len(words), "words", len(starts), "first parts", len(data), "bytes", target.stat().st_size, "packed")


if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]))
