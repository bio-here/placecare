# <img src="assets/mark.svg" width="52" height="52" align="absmiddle" alt=""> placecare

[Bio-Here](https://github.com/bio-here/bio-here) · [Guide](https://bio-here.github.io/project/placecare) · [Releases](https://github.com/bio-here/placecare/releases) · [crates.io](https://crates.io/crates/placecare) · [Rust API](https://docs.rs/placecare) · [中文](README-zh.md)

placecare provides a local CLI and Rust library for the [PLACE archive](https://dbarchive.biosciencedbc.jp/en/place/data-3.html). See the [data notice](PLACE-DATA.md) for provenance and redistribution terms. No upload or live database is needed.

## Build and verify this checkout

This guide covers **placecare 2.0.0**. Run `placecare --version` to check an existing installation. See the [upgrade notes](CHANGELOG.md) before using scripts written for 1.1.0.

For a fresh checkout, run `cargo fetch --locked` once with a network connection. After that, run these commands from the crate directory:

```shell
cargo build --locked --offline
cargo run --locked --offline -- --data-info
cargo run --locked --offline -- query --help
cargo run --locked --offline -- query --input-text=-300CORE
cargo run --locked --offline -- query -a -s S000001
cargo test --locked --offline
```

The two lookups return the same entry. Use `--input-text=` for an ID starting with a hyphen. To install this checkout, use `cargo install --path . --locked`. Published versions are available on [crates.io](https://crates.io/crates/placecare) and [GitHub Releases](https://github.com/bio-here/placecare/releases).

## CLI contract

Both `query` and `search` require exactly one of `-i/--input` (file) and `-s` (nonempty inline value: `--input-text` for query, `--input-seq` for search). No arguments or conflicting options cause a usage error. An empty file is a valid empty batch: zero result bytes.

`query` uses exact, case-sensitive IDs by default (`-q/--id`); `-a/--ac` selects accessions instead. A UTF-8 file supplies one key per line, without trimming or skipping blank lines. Results preserve order and duplicates. A hit is one line of three tab-separated fields labeled `ID:`, `Accession:`, `Description:`. A miss is a result, not a failure: `No result found<No.0>` for the first key (zero-based index), exit status 0 if I/O succeeds.

| Options | Destination |
| --- | --- |
| Neither flag or `-p/--print` alone | stdout only |
| `-w/--write` alone | File only; stdout stays empty |
| `-p -w` | File first, then identical bytes on stdout |
| `-o/--outfile PATH` | Requires `-w`; otherwise a usage error |

Without `-o`, `-w` creates `output_query.txt` (query) or `output.txt` (search) in the working directory. For compatibility, an explicit existing directory means **`output.txt` inside that directory for either command**. Otherwise supply a file path; missing parent directories are created. Use an existing directory when requesting directory mode.

Files are staged in the destination directory, flushed and synced before publication without replacement. Existing files, including the input, are never overwritten. Usage and I/O failures return nonzero, with diagnostics on stderr. File failure suppresses printing; a later stdout failure does not undo a completed file.

**Development checkout:** After preparing the report, both commands check the final file name before creating a temporary file. An existing entry, even a dangling symlink, stops the write. A file created by another process after this check is still protected at publication.

## Output compatibility

- Unlike older builds, default printing and default ID lookup are active, `-p -w` does both, and stdout contains no input echo, debug messages or success notices. No extra blank lines or trailing separator tabs are added.
- For a nonempty `search` batch, one `ID:` / `Count:` summary line per record comes first (including zero counts), then **one** detail header for the entire batch, not one per record. The whole report is not a rectangular TSV. The nine tab-separated detail fields, in order, are **Query ID, Query Start, Query End, Query Direction, Element ID, Element Length, Element Sequence, Element Accession, Element Description**. Text fields are not quoted or escaped. A separator after field nine in old rows produced a spurious tenth field.
- Coordinates are unchanged. For ASCII input, both directions use the original query's **1-based, half-open** interval `[Query Start, Query End)`. Start is included; End is excluded and can equal input length + 1. End − Start equals Element Length. Direction `1` means `+`, `0` means `-`. A hand-written interval `[1, 4)` covers positions 1–3. These are not the zero-based miss indices used by `query`.

## Rust API

With this crate as a dependency, the following example uses only embedded metadata:

```rust
use placecare::place_search::Search;

let rows = Search::query_elements_by_id(&["-300CORE", "not-a-key"]);
assert_eq!(rows[0].as_ref().unwrap().ac, "S000001");
assert!(rows[1].is_none());
let rows = Search::query_elements_by_ac(&["S000001"]);
assert_eq!(rows[0].as_ref().unwrap().id, "-300CORE");
```

Both methods return `Vec<Option<placecare::place_desc::SeqDesc>>`. The CLI selects three fields; `SeqDesc`'s separate `Display` still prints a 12-column header and row. `placecare::io::RecordDesc` exposes `try_from_file`, `try_from_reader`, `try_from_records` and `try_from_string`, all returning `std::io::Result<Vec<RecordDesc>>`. The legacy `from_*` methods still panic on errors. `Search::search_elements` now returns the first error instead of reporting partial success.

## Cite placecare

Lau, Z. (2026). *placecare* (Version 2.0.0) [Computer software]. Bio-Here. [Release v2.0.0](https://github.com/bio-here/placecare/releases/tag/v2.0.0).

Use the [citation file](CITATION.cff) or [download BibTeX](https://bio-here.github.io/citation#placecare). Cite the [PLACE paper](https://doi.org/10.1093/nar/27.1.297) separately when using the data. Record the source digest from `placecare --data-info`.

# License

- Software: [MIT](LICENSE).
- PLACE source and embedded database: [CC BY-SA 2.1 Japan](https://creativecommons.org/licenses/by-sa/2.1/jp/). Keep the attribution on redistribution. See the [data notice](PLACE-DATA.md).

Run `placecare --data-info` on a build from this source tree to view the snapshot, checksum and licenses offline. Older binaries may lack this option.

> PLACE © National Institute of Agrobiological Sciences licensed under CC Attribution-Share Alike 2.1 Japan
