# Changelog

**Unreleased.** Both commands now reject an occupied output name before creating a temporary file. The final no-overwrite check still protects files created during the write.

## 2.0.0

These changes are relative to [1.1.0](https://github.com/bio-here/placecare/releases/tag/v1.1.0). They are not in the published 1.1.0 binaries.

### Upgrade notes

- Both commands now print by default. Use `-w` for file-only output or `-p -w` for both destinations. `-o` requires `-w`. Choose a new file for each run. Existing paths are never replaced.
- Use exactly one input: `-i` for a file or `-s` for literal text. `query` defaults to ID lookup. Use `-a` for accessions. A missing key is a successful lookup with a zero-based miss index. A read or write failure returns a nonzero status.
- Scripts that parse the text report must handle a single detail header after the summaries and nine tab-separated fields without a trailing empty column. The coordinate convention has not changed. See [output compatibility](README.md#output-compatibility).
- Applications can use `RecordDesc::try_from_*` for recoverable reads. Older `from_*` methods can still panic. Batch failures now propagate to the caller. Metadata lookups no longer print debug text.

### Data and licensing

- Corrected missing spaces in wrapped descriptions and separated reference text. The source snapshot is unchanged. Expect some descriptions to differ from old reports.
- Builds verify the normalized source digest and regenerate the embedded database in the build directory. The previous binary database is excluded from the source package.
- `placecare --data-info` prints the snapshot and licensing details offline. The Rust software is MIT licensed. The source and adapted data use [CC BY-SA 2.1 Japan](https://dbarchive.biosciencedbc.jp/en/place/lic.html). See [PLACE-DATA.md](PLACE-DATA.md).

> PLACE © National Institute of Agrobiological Sciences licensed under CC Attribution-Share Alike 2.1 Japan
