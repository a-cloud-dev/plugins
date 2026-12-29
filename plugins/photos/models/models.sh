#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
here=$PWD
work=$here/../target/models
assets=$here/../surface/assets

sum() { if command -v sha256sum > /dev/null; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }

if [ -d "$assets" ] && (cd "$assets" && sum -c "$here/models.sha256" > /dev/null 2>&1); then exit; fi

fetch() { [ -f "$1" ] || { curl -fsSL -o "$1.part" "$2" && mv "$1.part" "$1"; }; }

mkdir -p "$work" "$assets"
cd "$work"
fetch yunet.onnx "https://huggingface.co/opencv/face_detection_yunet/resolve/3cc26e7f1014a5ee5d74a42acee58bafc9d0a310/face_detection_yunet_2023mar.onnx"
fetch sface.onnx "https://huggingface.co/opencv/face_recognition_sface/resolve/3d7082438a6e4551e840c9b2bb60b71e8da4b524/face_recognition_sface_2021dec.onnx"
sum -c "$here/sources.sha256" > /dev/null

[ -d tools ] || python3 -m venv tools
tools/bin/pip install --quiet --require-hashes --only-binary :all: -r "$here/tools.txt"
tools/bin/python "$here/small.py" "$work" 2> small.log
cp finder.onnx "$assets/finder.bin"
cp knower.onnx "$assets/knower.bin"
cd "$assets"
sum -c "$here/models.sha256"
