FlowLog 0.9.1
ddisasm 1.9.2

Ported from ddisasm's Soufflé `disassembly` program (x86-64, `souffle --show=transformed-ast`):

- integers: `int64`/`uint64`
- functors: UDFs (`udf.rs`) reading a byte image (`mkimage.py`), not GTIRB
- `as` casts, `min`/`max`, `substr`, `strlen`: UDFs
- record `stack_var`: two columns
- `range(...)`: recursive relation
- subsumption (`value_reg`, `resolved_reaches`): `min` lattice
- expressions in atoms: bound to variables
- `a.b` relation names: `a_D_b`
- `.plan` hints: dropped
- I/O: `.facts`/`.csv` files, hex facts to decimal (`normalize_facts.py`)
- FlowLog parser fix: `flowlog-0.9.1-type-name-prefix.patch`

## Use

Needs ddisasm 1.9.2, Rust, python3 with pyelftools.

```sh
git clone -b flowlog-1.9.2-x64 https://github.com/changliu98/ddisasm-flowlog
P=$PWD/ddisasm-flowlog/flowlog

# FlowLog compiler 0.9.1 with the parser fix
git clone https://github.com/flowlog-rs/flowlog
git -C flowlog checkout flowlog-compiler-v0.9.1
git -C flowlog apply $P/flowlog-0.9.1-type-name-prefix.patch
(cd flowlog && cargo build --release)

# compile the rules to an executable (~12 min)
flowlog/target/release/flowlog-compiler $P/ddisasm_x64.dl --str-intern --udf-file $P/udf.rs -o ddisasm_x64

# inputs from a binary (runs ddisasm), then run with 4 workers
$P/prepare.sh /usr/bin/du work/du
BDD_IMAGE=work/du/image.img ./ddisasm_x64 -F work/du/facts -D work/du/out -w 4
```

- `prepare.sh` writes `facts/` (the 42 input relations), `image.img` (the binary's section bytes, read by `udf.rs`) and `ref/` (ddisasm's own results).
- `out/` gets the 46 output relations as `<relation>.csv`, integers in decimal: the same tuples as `ref/disassembly/<relation>.csv`. `pe_exception_handler` (empty on ELF) is not written.
- `-w`: worker threads.
