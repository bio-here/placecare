use std::fmt::Write as _;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{ArgGroup, Args, Parser, Subcommand, builder::NonEmptyStringValueParser};
use placecare::io::{RecordDesc, SearchResult, SearchedDescList};
use placecare::place_desc::SeqDesc;
use placecare::place_search::Search;

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Cli) -> Result<(), Box<dyn std::error::Error>> {
    match args.command {
        None => {
            if args.data_info {
                writeln!(
                    io::stdout().lock(),
                    "{}\n\n{}",
                    include_str!("../PLACE-DATA.md"),
                    include_str!("../LICENSE")
                )?;
            }
        }
        Some(Commands::Search {
            input,
            input_seq,
            output,
        }) => {
            let records = match input {
                Some(path) => RecordDesc::try_from_file(&path)
                    .map_err(|e| format!("cannot read {}: {e}", path.display()))?,
                None => vec![RecordDesc::new(
                    "GhInput",
                    &input_seq.ok_or("missing input")?,
                )],
            };
            let results = Search::search_elements(&records)?;
            output.emit("output.txt", &format_search(results))?;
        }
        Some(Commands::Query {
            input,
            input_text,
            ac,
            output,
            ..
        }) => {
            let text;
            let keys = match input {
                Some(path) => {
                    text = fs::read_to_string(&path)
                        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
                    text.lines().collect::<Vec<_>>()
                }
                None => vec![input_text.as_deref().ok_or("missing input")?],
            };
            let results = if ac {
                Search::query_elements_by_ac(&keys)
            } else {
                Search::query_elements_by_id(&keys)
            };
            output.emit("output_query.txt", &format_query(results))?;
        }
    }
    Ok(())
}

fn format_search(results: Vec<SearchResult<'_>>) -> String {
    let mut text = String::new();
    if results.is_empty() {
        return text;
    }
    let mut rows = Vec::new();
    for result in results {
        writeln!(text, "ID: {}\tCount: {}", result.id, result.count).unwrap();
        rows.extend(result.search_descs);
    }
    write!(text, "{}", SearchedDescList(rows)).unwrap();
    text
}

fn format_query(results: Vec<Option<SeqDesc>>) -> String {
    let mut text = String::new();
    for (i, result) in results.into_iter().enumerate() {
        match result {
            Some(row) => writeln!(
                text,
                "ID: {}\tAccession: {}\tDescription: {}",
                row.id, row.ac, row.de
            ),
            None => writeln!(text, "No result found<No.{i}>"),
        }
        .unwrap();
    }
    text
}

#[derive(Args)]
struct Output {
    /// Print to stdout (default unless -w; use -p -w for both)
    #[arg(short, long)]
    print: bool,

    /// Write a new file without overwriting existing files
    #[arg(short, long)]
    write: bool,

    /// Output file (requires -w); an existing directory selects its output.txt
    #[arg(short, long, requires = "write")]
    outfile: Option<PathBuf>,
}

impl Output {
    fn emit(&self, default_name: &str, text: &str) -> Result<(), String> {
        if self.write {
            let path = match &self.outfile {
                Some(path) if path.is_dir() => path.join("output.txt"),
                Some(path) if path.to_string_lossy().ends_with(std::path::is_separator) => {
                    return Err(format!("not an existing directory: {}", path.display()));
                }
                Some(path) => path.clone(),
                None => PathBuf::from(default_name),
            };
            write_content(&path, |file| file.write_all(text.as_bytes()))
                .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        }
        if self.print || !self.write {
            let mut stdout = io::stdout().lock();
            stdout
                .write_all(text.as_bytes())
                .and_then(|_| stdout.flush())
                .map_err(|e| format!("cannot write stdout: {e}"))?;
        }
        Ok(())
    }
}

fn write_content(
    path: &Path,
    write: impl FnOnce(&mut fs::File) -> io::Result<()>,
) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    // A dangling symlink still occupies the destination name.
    match fs::symlink_metadata(path) {
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "refusing to overwrite an existing path",
            ));
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    write(temp.as_file_mut())?;
    temp.flush()?;
    temp.as_file().sync_all()?;
    // Check for conflicts at publication, not just before writing the data.
    temp.persist_noclobber(path).map_err(|e| e.error)?;
    Ok(())
}

#[derive(Parser)]
#[command(next_line_help = true)]
#[command(
    author = "bio-here",
    version,
    about = "Cis-regulatory element search tool using PLACE database",
    long_about = None
)]
#[command(arg_required_else_help = true, args_conflicts_with_subcommands = true)]
struct Cli {
    /// Show the bundled PLACE snapshot, data attribution and software license
    #[arg(long)]
    data_info: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Search for elements
    #[command(group(ArgGroup::new("source").required(true).args(["input", "input_seq"])))]
    #[command(after_help = "With -w and no -o, write output.txt in the working directory.")]
    Search {
        /// Input file path
        #[arg(short, long)]
        input: Option<PathBuf>,

        /// Input sequence
        #[arg(short = 's', long, value_parser = NonEmptyStringValueParser::new())]
        input_seq: Option<String>,

        #[command(flatten)]
        output: Output,
    },

    /// Query PLACE metadata by ID (default) or accession
    #[command(group(ArgGroup::new("source").required(true).args(["input", "input_text"])))]
    #[command(after_help = "With -w and no -o, write output_query.txt in the working directory.")]
    Query {
        /// UTF-8 file with one key per line
        #[arg(short, long)]
        input: Option<PathBuf>,

        /// One key; for a leading hyphen use --input-text=-300CORE
        #[arg(short = 's', long, value_parser = NonEmptyStringValueParser::new())]
        input_text: Option<String>,

        /// Look up IDs (default)
        #[arg(short = 'q', long, conflicts_with = "ac")]
        id: bool,

        /// Look up accessions
        #[arg(short = 'a', long)]
        ac: bool,

        #[command(flatten)]
        output: Output,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use placecare::io::SearchedDesc;

    #[test]
    fn existing_output_is_rejected_before_writing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("report");
        fs::write(&path, b"original").unwrap();

        let err = write_content(&path, |_| panic!("writer ran for an existing file")).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&path).unwrap(), b"original");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn dangling_output_link_is_not_a_free_name() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("report");
        std::os::unix::fs::symlink("missing", &path).unwrap();

        let err = write_content(&path, |_| panic!("writer ran for a dangling link")).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_link(&path).unwrap(), Path::new("missing"));
        assert!(!dir.path().join("missing").exists());
    }

    #[test]
    fn interrupted_write_never_publishes_partial_data() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("report");
        let result = write_content(&path, |file| {
            file.write_all(b"partial")?;
            assert!(!path.exists());
            Err(io::Error::other("interrupted write"))
        });
        assert_eq!(result.unwrap_err().to_string(), "interrupted write");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);

        // Another writer creates the destination while our temporary file is open.
        let result = write_content(&path, |file| {
            file.write_all(b"ours")?;
            fs::write(&path, b"theirs")
        });
        assert!(result.is_err());
        assert_eq!(fs::read(&path).unwrap(), b"theirs");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn manual_rows_keep_boundaries_and_share_a_single_header() {
        // Formatting only: the seventh field is deliberately redacted.
        let first = SearchedDesc::new("one", 1, 4, 1, "E1", 3, "…", "A1", "中文, \"quote\"");
        let last = SearchedDesc::new("two", 5, 6, 0, "E2", 1, "…", "A2", "end");
        let text = format_search(vec![
            SearchResult::new("one", vec![first]),
            SearchResult::new("zero", vec![]),
            SearchResult::new("two", vec![last]),
        ]);
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(
            lines[..3],
            [
                "ID: one\tCount: 1",
                "ID: zero\tCount: 0",
                "ID: two\tCount: 1"
            ]
        );
        assert_eq!(lines.len(), 6);
        assert_eq!(
            lines[3],
            "Query ID\tQuery Start\tQuery End\tQuery Direction\tElement ID\tElement Length\tElement Sequence\tElement Accession\tElement Description"
        );
        assert_eq!(lines[4], "one\t1\t4\t1\tE1\t3\t…\tA1\t中文, \"quote\"");
        assert_eq!(lines[5], "two\t5\t6\t0\tE2\t1\t…\tA2\tend");
        for line in &lines[4..] {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 9);
            let number = |i: usize| fields[i].parse::<usize>().unwrap();
            assert_eq!(number(2) - number(1), number(5));
        }
        assert!(text.ends_with("end\n"));
    }
}
