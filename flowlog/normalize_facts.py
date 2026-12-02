#!/usr/bin/env python3
"""Rewrite ddisasm's input facts with every integer column in decimal, for
ddisasm_x64.dl.

usage: normalize_facts.py <ddisasm_x64.dl> <ddisasm-debug-dir>/disassembly <out-dir>

ddisasm's --debug-dir writes addresses in hex (0x9ca8); FlowLog's loader reads
integer columns only in decimal.  The input relations and their column types
are taken from the program's own .input/.decl/.type lines; only integer
columns are touched, symbols are copied byte for byte.
"""
import os
import re
import sys

PRIMITIVE_INT = re.compile(r"^u?int(8|16|32|64)$")


def main():
    prog_path, src, dst = sys.argv[1:4]
    text = open(prog_path).read()
    base = dict(re.findall(r"^\.type\s+(\w+)\s*<:\s*(\w+)\s*$", text, re.M))
    decls = {}
    for name, cols in re.findall(r"^\.decl\s+(\w+)\((.*)\)\s*$", text, re.M):
        decls[name] = [c.split(":")[1].strip() for c in cols.split(",") if c.strip()]
    inputs = re.findall(r'^\.input\s+(\w+)\(.*?filename="([^"]+)"', text, re.M)

    def is_int(t):
        seen = set()
        while t in base and t not in seen:
            seen.add(t)
            t = base[t]
        return bool(PRIMITIVE_INT.match(t))

    os.makedirs(dst, exist_ok=True)
    converted = 0
    for name, filename in inputs:
        numeric = [is_int(t) for t in decls[name]]
        path, out = os.path.join(src, filename), os.path.join(dst, filename)
        if not os.path.exists(path):
            open(out, "w").close()
            continue
        with open(path, "rb") as f, open(out, "wb") as g:
            for line in f:
                parts = line.rstrip(b"\n").split(b"\t")
                for i, p in enumerate(parts):
                    if i < len(numeric) and numeric[i] and (p.startswith(b"0x") or p.startswith(b"-0x")):
                        parts[i] = str(int(p.decode(), 16)).encode()
                        converted += 1
                g.write(b"\t".join(parts) + b"\n")
    print(f"normalize_facts: {len(inputs)} input relations, {converted} hex values -> decimal, {dst}")


if __name__ == "__main__":
    main()
