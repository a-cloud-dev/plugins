import argparse
import base64
import hashlib
import io
import re
import urllib.request
import zipfile
from pathlib import Path

VERSION = "0.21.0"
RELEASE_SHA256 = "d67f3efca648206a0c986edb2a23f1fecb8cab4ec7539682abadf1acdad20be9"
URL = f"https://github.com/storytold/figcraft/releases/download/v{VERSION}/figcraft-web-{VERSION}.zip"
MAX_ARCHIVE_BYTES = 16 * 1024 * 1024
BASE = Path(__file__).resolve().parents[1]
SCRIPT = re.compile(r'<script type="module">.*?</script>', re.S)
PRELOAD = re.compile(r'<link rel="(?:modulepreload|preload)"[^>]*>')
WASM_HEADER = """
<script id="acloud-figcraft-module" type="application/octet-stream">
{data}
</script>
<script type="module">
{snippet}
{bindgen}
{live}
{bridge}
const designLive = createDriveLive();
const DriveSocket = designLive.DriveSocket;
const designCanvas = document.querySelector("#figcraft_canvas");
const failDesignLoad = connectDrive(designCanvas, window, designLive);
try {{
    const encoded = document.querySelector("#acloud-figcraft-module");
    const compressed = Uint8Array.fromBase64(encoded.textContent);
    encoded.remove();
    const response = new Response(new Blob([compressed]).stream().pipeThrough(new DecompressionStream("gzip")), {{
        headers: {{ "Content-Type": "application/wasm" }}
    }});
    await __wbg_init({{ module_or_path: response }});
}} catch (error) {{
    failDesignLoad();
    document.querySelector("#figcraft_loading").textContent = "Design requires a current browser with WebAssembly and WebGL.";
    console.error("Could not start FigCraft:", error);
}}
</script>
"""


def download() -> bytes:
    with urllib.request.urlopen(URL, timeout=90) as response:
        return response.read(MAX_ARCHIVE_BYTES + 1)


def pack(archive: bytes, assets: Path):
    if len(archive) > MAX_ARCHIVE_BYTES or hashlib.sha256(archive).hexdigest() != RELEASE_SHA256:
        raise ValueError(f"FigCraft {VERSION} web artifact SHA-256 mismatch")
    with zipfile.ZipFile(io.BytesIO(archive)) as upstream:
        root = f"figcraft-web-{VERSION}/"
        names = upstream.namelist()
        bindgen_name, = (name for name in names if re.fullmatch(root + r"figcraft-web-[a-f0-9]+\.js", name))
        binary_name, = (name for name in names if re.fullmatch(root + r"figcraft-web-[a-f0-9]+_bg\.wasm\.bin", name))
        snippet_name, = (name for name in names if re.fullmatch(root + r"snippets/eframe-[a-f0-9]+/inline0\.js", name))
        bindgen = upstream.read(bindgen_name).decode("utf-8")
        bindgen, replaced = re.subn(r"^import \{ egui_text_agent_activate, egui_text_agent_listener, egui_text_agent_session \} from '\./snippets/eframe-[a-f0-9]+/inline0\.js';\n", "", bindgen)
        if replaced != 1 or re.search(r"^import\s", bindgen, re.M):
            raise ValueError("Unexpected FigCraft module imports")
        socket = "new WebSocket(getStringFromWasm0(arg0, arg1))"
        if bindgen.count(socket) != 1 or len(re.findall(r"\bnew WebSocket\b", bindgen)) != 1:
            raise ValueError("Unexpected FigCraft WebSocket constructor")
        bindgen = bindgen.replace(socket, "new DriveSocket(getStringFromWasm0(arg0, arg1))")
        snippet = upstream.read(snippet_name).decode("utf-8")
        bridge = (BASE / "tools" / "bridge.js").read_text(encoding="utf-8")
        live = (BASE / "tools" / "live.js").read_text(encoding="utf-8")
        if any("</script" in source.lower() for source in (bindgen, snippet, bridge, live)):
            raise ValueError("FigCraft source cannot be inlined safely")
        html = upstream.read(root + "index.html").decode("utf-8")
        html, original_scripts = SCRIPT.subn("", html)
        old_canvas = '<canvas id="figcraft_canvas"></canvas>'
        if original_scripts != 1 or html.count(old_canvas) != 1:
            raise ValueError("Unexpected FigCraft entry page structure")
        html = PRELOAD.sub("", html).replace("<title>FigCraft</title>", "<title>a.cloud Design</title>")
        html = html.replace(old_canvas,
            '<canvas id="figcraft_canvas" data-host="page" data-save="managed" data-control></canvas>')
        data = base64.b64encode(upstream.read(binary_name)).decode("ascii")
        inline = WASM_HEADER.format(data=data, snippet=snippet, bindgen=bindgen, bridge=bridge, live=live)
        html = html.replace("</body>", inline + "</body>")
        assets.mkdir(parents=True, exist_ok=True)
        (assets / "editor.html").write_text(html, encoding="utf-8")
        licenses = assets / "figcraft-licenses"
        licenses.mkdir(exist_ok=True)
        for name in names:
            basename = Path(name).name
            if basename in {"LICENSE-APACHE", "LICENSE-MIT", "NOTICE"} or (basename.startswith("OFL-") and basename.endswith(".txt")):
                (licenses / basename).write_bytes(upstream.read(name))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--archive", type=Path, help="Local copy of the pinned, checksum-verified upstream web release")
    parser.add_argument("--assets", type=Path, default=BASE / "assets")
    args = parser.parse_args()
    archive = args.archive.read_bytes() if args.archive else download()
    pack(archive, args.assets)


if __name__ == "__main__":
    main()
