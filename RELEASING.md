# Shipping placecare with PLACE data

The [software license](LICENSE) and the [PLACE notice](PLACE-DATA.md) apply to different parts of the package. Include both with every distribution.

## Before publishing

1. Read `PLACE-DATA.md` at the release tag. Verify the archive source, credit, changes and checksum against the snapshot being shipped. Do not update the recorded digest just to make a failing build pass.
2. Run `cargo package --locked` in a clean checkout. Inspect the resulting `.crate` archive. It must contain `LICENSE`, `PLACE-DATA.md` and `db_place/place.seq`. It must not include the legacy `src/db_file/place.db`.
3. Run `placecare --data-info` on each candidate binary outside the source checkout. Verify the credit, license links, MIT text and snapshot digest. Do not list an untested platform as verified.
4. Include `LICENSE` and `PLACE-DATA.md` next to the executable in each download bundle. For a standalone executable, also attach both files to the release. Keep the offline notice available in the executable itself.
5. Include the following credit in the release description. Link to the data notice at the release tag, not a moving branch. Check the resulting page and attachments after publication.

## Release description credit

> PLACE © National Institute of Agrobiological Sciences licensed under CC Attribution-Share Alike 2.1 Japan
>
> Bio-Here formats the [PLACE archive](https://dbarchive.biosciencedbc.jp/en/place/data-3.html) records and embeds an indexed database. The source and adapted data are distributed under [CC BY-SA 2.1 Japan](https://creativecommons.org/licenses/by-sa/2.1/jp/). See the [archive terms](https://dbarchive.biosciencedbc.jp/en/place/lic.html) for redistribution requirements. The placecare software is licensed under MIT.

For older releases, check the historical package before adding a snapshot identifier or claiming support for `--data-info`. Do not replace published binaries in place.
