#!/usr/bin/env python3
"""Write the flat byte image that udf.rs reads (BDD_IMAGE) for one binary at
its own addresses.

usage: mkimage.py <binary> <ddisasm-debug-dir>/disassembly <image-out>

The image holds the bytes of every initialized, loaded section, keyed by the
section's address, as ddisasm's `section` and `section_property` facts list
them: the bytes ddisasm's functors can read.  Format (little endian):
  u64 magic 'BDDIMG02', u64 nranges, u64 nforward (always 0 here),
  nranges * { u64 start, u64 size, u64 blob_offset }, sorted by start,
  blob bytes.
"""
import os
import struct
import sys
from collections import defaultdict

from elftools.elf.elffile import ELFFile

MAGIC = 0x3230474D49444442  # "BDDIMG02"


def rows(facts_dir, rel):
    with open(os.path.join(facts_dir, rel + ".facts"), errors="surrogateescape") as f:
        return [line.rstrip("\n").split("\t") for line in f if line.strip()]


def num(s):
    return int(s, 16) if s.startswith("0x") else int(s)


def main():
    elf_path, facts_dir, out = sys.argv[1:4]
    props = defaultdict(set)
    for n, p in rows(facts_dir, "section_property"):
        props[n].add(p)
    secs = [(num(ea), int(size), n) for n, size, ea, _align, _idx in rows(facts_dir, "section")]
    ranges = []
    with open(elf_path, "rb") as f:
        elf = ELFFile(f)
        by_key = {(s["sh_addr"], s["sh_size"], s.name): s for s in elf.iter_sections()}
        for beg, size, n in secs:
            s = by_key.get((beg, size, n))
            if s is not None and s["sh_type"] != "SHT_NOBITS" and "Loaded" in props[n]:
                ranges.append((beg, s.data()))
    ranges.sort(key=lambda r: r[0])
    with open(out, "wb") as f:
        f.write(struct.pack("<QQQ", MAGIC, len(ranges), 0))
        off = 0
        for start, data in ranges:
            f.write(struct.pack("<QQQ", start, len(data), off))
            off += len(data)
        for _start, data in ranges:
            f.write(data)
    print(f"mkimage: {len(ranges)} ranges, {sum(len(d) for _, d in ranges)} bytes -> {out}")


if __name__ == "__main__":
    main()
