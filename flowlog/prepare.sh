#!/bin/bash
# Inputs for ddisasm_x64.dl from one binary, with stock ddisasm 1.9.2 as the
# front end (its facts format is what the program expects).
#
# usage: flowlog/prepare.sh <binary> <out-dir>
#   <out-dir>/facts/      the 42 input relations, integers in decimal
#   <out-dir>/image.img   the binary's initialized sections, for the functors (BDD_IMAGE)
#   <out-dir>/ref/        everything ddisasm derived (--debug-dir): the reference
#                         to compare the program's outputs with
# requires: ddisasm 1.9.2 on PATH, python3 with pyelftools
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
bin=$1; out=$2
rm -rf "$out/facts" "$out/ref"; mkdir -p "$out"
ddisasm "$bin" --debug-dir "$out/ref" -j 1 > "$out/ddisasm.log" 2>&1
python3 "$HERE/normalize_facts.py" "$HERE/ddisasm_x64.dl" "$out/ref/disassembly" "$out/facts"
python3 "$HERE/mkimage.py" "$bin" "$out/ref/disassembly" "$out/image.img"
