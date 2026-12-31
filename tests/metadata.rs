use placecare::db::PLACE_DB;
use placecare::place_desc::SeqDesc;
use sha2::{Digest, Sha256};
use std::process::Command;

const SOURCE: &str = include_str!("../db_place/place.seq");

fn entry(id: &str) -> &'static SeqDesc {
    &PLACE_DB.seq_desc.all[PLACE_DB.seq_index.id_index[id]]
}

#[test]
fn embedded_text_matches_every_source_section() {
    // Use the source's explicit XX section boundaries, independently of the
    // parser's field transitions. Missing reference fields stay absent.
    let lines: Vec<_> = SOURCE.lines().collect();
    let records: Vec<_> = lines
        .split(|line| *line == "//")
        .filter(|block| !block.is_empty())
        .collect();
    let db = &*PLACE_DB;
    assert_eq!(records.len(), 469);
    assert_eq!(db.seq_desc.all.len(), records.len());
    assert_eq!(db.seq_index.id_index.len(), records.len());
    assert_eq!(db.seq_index.ac_index.len(), records.len());

    for (i, block) in records.iter().enumerate() {
        let row = &db.seq_desc.all[i];
        for (tag, actual) in [
            ("ID", &row.id),
            ("AC", &row.ac),
            ("DE", &row.de),
            ("RA", &row.ra),
            ("RT", &row.rt),
            ("RL", &row.rl),
            ("RD", &row.rd),
            ("RC", &row.rc),
        ] {
            let prefix = format!("{tag}   ");
            let sections: Vec<_> = block
                .split(|line| *line == "XX")
                .map(|section| {
                    section
                        .iter()
                        .filter_map(|line| line.strip_prefix(&prefix))
                        .map(str::trim)
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .filter(|text| !text.is_empty())
                .collect();
            assert_eq!(actual, &sections.join(" | "), "{} {tag}", row.id);
        }
        assert_eq!(db.seq_index.id_index[&row.id], i);
        assert_eq!(db.seq_index.ac_index[&row.ac], i);
        assert!(!row.de.contains("ispreferentially"));
        assert!(!row.de.contains("ofmaize"));
    }
}

#[test]
fn punctuation_and_citation_boundaries() {
    for id in ["PALBOXAPC", "PALBOXLPC", "PALBOXPPC"] {
        assert!(entry(id).de.contains("elicitor- or light-mediated"), "{id}");
    }
    assert!(entry("AS1CAMV").de.contains("from -85 to -58"));
    assert!(entry("AUXRETGA2GMGH3").de.contains("Liu et al. (1997);"));
    assert!(entry("CBFHV").de.contains("CBF = C-repeat"));
    assert!(entry("ABRERATCAL").ra.ends_with("Fromm H."));
    assert!(entry("BIHD1OS").rc.ends_with("OsBIHD1 protein;"));
    let row = entry("-300CORE");
    assert!(row.ra.contains("Kreis M | Colot V"));
    assert!(row.rt.contains("barley, wheat and maize. | Localization"));
    assert!(row.rl.contains("(1985) | EMBO J"));
    assert!(row.rd.contains("X03103; | PubMed: 15467781 | PubMed:"));
}

fn cli(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_placecare"))
        .current_dir(env!("CARGO_TARGET_TMPDIR"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn query_prints_repaired_descriptions_by_id_and_accession() {
    let by_id = cli(&["query", "--id", "--input-text=-141NTG13", "--print"]);
    assert!(by_id.contains("Accession: S000335"));
    assert!(by_id.contains("TGA1a is preferentially expressed"));
    assert!(!by_id.contains("ispreferentially"));

    let by_ac = cli(&["query", "--ac", "--input-text=S000001", "--print"]);
    assert!(by_ac.contains("ID: -300CORE"));
    assert!(by_ac.contains("genes of maize;"));
    assert!(!by_ac.contains("ofmaize"));
}

#[test]
fn data_info_includes_both_notices_offline() {
    assert!(cli(&["--help"]).contains("--data-info"));
    let info = cli(&["--data-info"]);
    assert!(info.contains(include_str!("../PLACE-DATA.md")));
    assert!(info.contains(include_str!("../LICENSE")));
    let digest = Sha256::digest(SOURCE.replace("\r\n", "\n").as_bytes());
    let version = format!("- SHA-256: {digest:x}");
    assert!(info.lines().any(|line| line == version));
}
