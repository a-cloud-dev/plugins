import json, subprocess, sys, unicodedata
from pathlib import Path

folder = Path(sys.argv[1])
is_told = "--tell" in sys.argv
truth = json.loads((folder / "truth.json").read_text())
names = sorted(truth)
program = Path(__file__).parent.parent / "target/debug/examples/facts"
said = subprocess.run([str(program), *(str(folder / name) for name in names)], capture_output=True, text=True, check=True).stdout
found = {Path(row["file"]).name: row["facts"] for row in map(json.loads, said.splitlines())}


def plain(text):
    if not isinstance(text, str):
        return text
    letters = unicodedata.normalize("NFKD", text.replace("ß", "ss")).lower()
    return " ".join("".join(one for one in letters if not unicodedata.combining(one)).split())


for field in ["date", "amount", "currency", "number", "sender", "kind"]:
    right = wrong = missed = invented = none = 0
    for name in names:
        wanted, got = truth[name][field], found[name][field]
        accepted = [plain(one) for one in (wanted if isinstance(wanted, list) else [wanted])]
        got = plain(got)
        if got in accepted:
            right += got is not None
            none += got is None
            continue
        invented += accepted == [None]
        missed += got is None
        wrong += got is not None and accepted != [None]
        if is_told:
            print(f"  {name} {field}: {got!r} instead of {accepted!r}")
    there = right + wrong + missed
    print(f"{field:9} right {right}/{there}, wrong {wrong}, not found {missed}, proposed without need {invented}/{invented + none}")
