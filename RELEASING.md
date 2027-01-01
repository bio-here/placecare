# Shipping placecare with PLACE data

The [software license](LICENSE) and the [PLACE notice](PLACE-DATA.md) apply to different parts of the package. Include both with every distribution.

## Automated release steps

1. Push to `dev` for a rehearsal. The [release workflow](.github/workflows/release.yml) requires Windows x64 and Linux x64. The [Apple Silicon workflow](.github/workflows/macos.yml) runs separately. A ready, verified Mac download from the same commit and ref joins the kit. Otherwise the notes explain its absence. A late result never changes an existing release. Download `release-kit` from the Actions run within 14 days. Extract the outer ZIP and run `sha256sum -c SHA256SUMS` in its directory. On macOS use `shasum -a 256 -c SHA256SUMS`.
2. Review the data checklist below. Finalize the first changelog heading as `## X.Y.Z`, without `(unreleased)`. Match the version in `Cargo.toml` and `Cargo.lock`. Merge the reviewed commit into `main` before creating a new `vX.Y.Z` tag at that commit.
3. A new tag runs the same tests and creates a **draft** only. Branch pushes and manual rehearsals cannot create drafts. Check both required archives, any included macOS archive, checksums, tag and PLACE notice before publishing the draft manually. Never move a tag or replace published assets. Inspect a partial draft before retrying.
4. To publish the crate, configure the `crates-io` GitHub environment with required reviewers and allow only `main`. Register this repository, `publish.yml` and that environment as a [trusted publisher](https://crates.io/docs/trusted-publishing) on crates.io. Do not add a permanent registry key.
5. After publishing the GitHub release, run [Publish crate after review](.github/workflows/publish.yml) from `main`. Enter `vX.Y.Z` and `placecare@X.Y.Z`. Check the commit shown by the dry run, then approve the environment job. Without required reviewers the preflight stops. Publishing to crates.io is irreversible for this version.

## Before publishing

1. Read `PLACE-DATA.md` at the release tag. Verify the archive source, credit, changes and checksum against the snapshot being shipped. Do not update the recorded digest just to make a failing build pass.
2. Run `cargo package --locked` in a clean checkout. Inspect the resulting `.crate` archive. It must contain `LICENSE`, `PLACE-DATA.md` and `db_place/place.seq`. It must not include the legacy `src/db_file/place.db`.
3. Run `placecare --data-info` on each candidate binary outside the source checkout. Verify the credit, license links, MIT text and snapshot digest. Do not list an untested platform as verified.
4. Include `LICENSE` and `PLACE-DATA.md` next to the executable in each download bundle. For a standalone executable, also attach both files to the release. Keep the offline notice available in the executable itself.
5. Include the following credit in the release description. Link to the data notice at the release tag, not a moving branch. Check the resulting page and attachments after publication.

## Check the Zenodo archive

Before tagging, validate [CITATION.cff](CITATION.cff) against the new version. Check the author and versioned links. Omit the previous commit, date and DOI if their replacements are unknown. Do not use a placeholder DOI.

Publishing the GitHub release triggers the [Zenodo integration](https://help.zenodo.org/docs/vcs/enable-repository/). Match the archive to the tag. Confirm the MIT code license and the separate PLACE data terms and credit in [PLACE-DATA.md](PLACE-DATA.md). The PLACE paper DOI is not the software DOI.

Verify the software version DOI before adding it to the citation file, README and versioned BibTeX in a follow-up commit. Use the concept DOI for the project as a whole. If archiving fails, check the integration before retrying. Do not move a tag, republish the release or upload a duplicate.

## Release description credit

> PLACE © National Institute of Agrobiological Sciences licensed under CC Attribution-Share Alike 2.1 Japan
>
> Bio-Here formats the [PLACE archive](https://dbarchive.biosciencedbc.jp/en/place/data-3.html) records and embeds an indexed database. The source and adapted data are distributed under [CC BY-SA 2.1 Japan](https://creativecommons.org/licenses/by-sa/2.1/jp/). See the [archive terms](https://dbarchive.biosciencedbc.jp/en/place/lic.html) for redistribution requirements. The placecare software is licensed under MIT.

For older releases, check the historical package before adding a snapshot identifier or claiming support for `--data-info`. Do not replace published binaries in place.
