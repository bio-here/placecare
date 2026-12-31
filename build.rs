use bincode::Encode;
use env_logger::Builder;
use log::info;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=db_place/place.seq");
    println!("cargo:rerun-if-changed=PLACE-DATA.md");
    Builder::new().filter_level(log::LevelFilter::Info).init();

    let source = fs::read_to_string("db_place/place.seq")
        .expect("Cannot read db_place/place.seq as UTF-8")
        .replace("\r\n", "\n");
    let notice = fs::read_to_string("PLACE-DATA.md").expect("Cannot read PLACE-DATA.md as UTF-8");
    let mut hashes = notice.lines().filter_map(|s| s.strip_prefix("- SHA-256: "));
    let (Some(expected), None) = (hashes.next(), hashes.next()) else {
        panic!("PLACE-DATA.md must contain exactly one '- SHA-256: <digest>' line");
    };
    let actual = format!("{:x}", Sha256::digest(source.as_bytes()));
    if actual != expected {
        panic!(
            "db_place/place.seq SHA-256 mismatch after CRLF to LF normalization: \
             expected {expected} (PLACE-DATA.md), got {actual}"
        );
    }

    let seq_descs = SeqDesc::from_place_seq(&source);
    let place_index = PlaceIndex::from_descs(&seq_descs);
    let place_seq = SeqBuilder::from_seq_builder(seq_descs);
    let place_db = PlaceDB::new(place_seq, place_index);

    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo must set OUT_DIR"));
    let config = bincode::config::standard().with_variable_int_encoding();
    let bytes = bincode::encode_to_vec(place_db, config).expect("Failed to serialize place_db");
    fs::write(out_dir.join("place.db"), bytes).expect("Failed to write OUT_DIR/place.db");
}

#[derive(Encode, Debug)]
pub struct PlaceDB {
    pub seq_desc: SeqBuilder,
    pub seq_index: PlaceIndex,
}

impl PlaceDB {
    fn new(desc: SeqBuilder, index: PlaceIndex) -> PlaceDB {
        PlaceDB {
            seq_desc: desc,
            seq_index: index,
        }
    }
}
#[derive(Encode, Debug)]
pub struct SeqBuilder {
    pub exact: Vec<SeqDesc>,
    pub iupac: Vec<SeqDesc>,
    pub all: Vec<SeqDesc>,
}

impl SeqBuilder {
    pub fn from_seq_builder(seq: Vec<SeqDesc>) -> SeqBuilder {
        let (mut v_exact, mut v_iupac) = (Vec::new(), Vec::new());

        seq.clone()
            .into_iter()
            .filter(|desc| desc.sq.chars().all(|c| matches!(c, 'A' | 'C' | 'G' | 'T')))
            .for_each(|desc| {
                v_exact.push(desc);
            });

        seq.clone()
            .into_iter()
            .filter(|desc| {
                desc.sq.chars().any(|c| {
                    matches!(
                        c,
                        'R' | 'Y' | 'M' | 'K' | 'S' | 'W' | 'B' | 'D' | 'H' | 'V' | 'N'
                    )
                })
            })
            .for_each(|desc| {
                v_iupac.push(desc);
            });

        SeqBuilder {
            exact: v_exact,
            iupac: v_iupac,
            all: seq,
        }
    }
}

#[derive(Encode, Debug, Clone)]
pub struct SeqDesc {
    pub id: String,
    pub ac: String,      // accession number
    pub dt: String,      // date
    pub de: String,      // description
    pub kw: Vec<String>, // keywords
    pub os: String,      // organism source
    pub ra: String,      // reference authors
    pub rt: String,      // reference title
    pub rl: String,      // reference location
    pub rd: String,      // reference details
    pub rc: String,      // reference comments
    pub sq: String,      // sequence
}

// In this snapshot wraps are between words, even "elicitor-" / "or"
// and "to" / "-58". Keep punctuation and interior whitespace verbatim.
// Separate distinct citations without introducing new rows in tabular output.
fn append_text(field: &mut String, value: &str, continuation: bool) {
    if !field.is_empty() {
        field.push_str(if continuation { " " } else { " | " });
    }
    field.push_str(value.trim());
}

impl SeqDesc {
    fn new(
        id: String,
        ac: String,
        dt: String,
        de: String,
        kw: Vec<String>,
        os: String,
        ra: String,
        rt: String,
        rl: String,
        rd: String,
        rc: String,
        sq: String,
    ) -> Self {
        Self {
            id,
            ac,
            dt,
            de,
            kw,
            os,
            ra,
            rt,
            rl,
            rd,
            rc,
            sq,
        }
    }

    fn from_place_seq(seq: &str) -> Vec<SeqDesc> {
        // Length of seq is 470, based on place.seq
        let mut descs: Vec<SeqDesc> = Vec::with_capacity(470);

        seq.split("//")
            .filter(|s| !s.trim().is_empty())
            .for_each(|seq_block| {
                let lines: Vec<_> = seq_block
                    .lines()
                    .map(|l| l.trim())
                    .filter(|line| !line.is_empty())
                    .filter(|line| !line.starts_with("XX"))
                    .collect();

                let (&id, rest) = lines.split_first().unwrap();
                let (&sq, rest) = rest.split_last().unwrap();
                let id = id[2..].trim().to_string();
                let sq = sq.trim().to_string();

                let mut ac = String::new();
                let mut dt = String::new();
                let mut de = String::new();
                let mut kw = Vec::new();
                let mut os = String::new();
                let mut ra = String::new();
                let mut rt = String::new();
                let mut rl = String::new();
                let mut rd = String::new();
                let mut rc = String::new();

                let mut previous = "";
                for &line in rest {
                    if line.len() < 2 {
                        continue;
                    }

                    let tag = &line[..2];
                    let continuation = previous == tag;
                    previous = tag;
                    match tag {
                        "ID" | "SQ" => {} // Processed on line 63, 64
                        "AC" => ac.push_str(&line[2..].trim()),
                        "DT" => dt.push_str(&line[2..].trim()),
                        "DE" => append_text(&mut de, &line[2..], continuation),
                        "KW" => {
                            kw.extend(
                                line[2..]
                                    .trim()
                                    .split(';')
                                    .map(|s| s.trim().to_string())
                                    .filter(|s| !s.is_empty()),
                            );
                        }
                        "OS" => os.push_str(&line[2..].trim()),
                        "RA" => append_text(&mut ra, &line[2..], continuation),
                        "RT" => append_text(&mut rt, &line[2..], continuation),
                        "RL" => append_text(&mut rl, &line[2..], continuation),
                        "RD" => append_text(&mut rd, &line[2..], continuation),
                        "RC" => append_text(&mut rc, &line[2..], continuation),
                        "" => {} // Other empty lines
                        _ => {
                            info!("Unknown line: {:?}", line);
                        }
                    }
                }

                descs.push(SeqDesc::new(id, ac, dt, de, kw, os, ra, rt, rl, rd, rc, sq));
            });
        // let mut writer =
        //     std::io::BufWriter::new(File::create("build.logs").expect("Failed to open log file"));
        // for desc in &descs {
        //     writeln!(&mut writer, "{:?}", desc).expect("Failed to write to log file");
        // }
        descs
    }
}

impl fmt::Display for SeqDesc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ID: {}, AC: {}, DT: {}, DE: {}, KW: {:?}, OS: {}, RA: {}, RT: {}, RL: {}, RD: {}, SQ: {}",
            self.id,
            self.ac,
            self.dt,
            self.de,
            self.kw,
            self.os,
            self.ra,
            self.rt,
            self.rl,
            self.rd,
            self.sq
        )
    }
}

#[derive(Encode, Debug)]
pub struct PlaceIndex {
    pub id_index: HashMap<String, usize>,
    pub ac_index: HashMap<String, usize>,
    // pub sq_index: HashMap<String, usize>   // Not unique
}

impl PlaceIndex {
    pub fn from_descs(descs: &[SeqDesc]) -> PlaceIndex {
        let mut id_index = HashMap::new();
        let mut ac_index = HashMap::new();

        for (p, desc) in descs.iter().enumerate() {
            id_index.insert(desc.id.clone(), p);
            ac_index.insert(desc.ac.clone(), p);
        }

        Self { id_index, ac_index }
    }
}
