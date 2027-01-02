use placecare::io::RecordDesc;
use placecare::place_search::Search;
use std::fs;
use std::process::{Command, Output};
use tempfile::TempDir;

fn sandbox() -> TempDir {
    tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap()
}

fn run(dir: &TempDir, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_placecare"))
        .current_dir(dir.path())
        .args(args)
        .output()
        .unwrap()
}

fn ok(dir: &TempDir, args: &[&str]) -> String {
    let output = run(dir, args);
    assert!(output.status.success(), "{args:?}: {output:?}");
    assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn fails(dir: &TempDir, args: &[&str], reason: &str) {
    let output = run(dir, args);
    assert!(!output.status.success(), "{args:?}: {output:?}");
    assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains(reason), "{args:?}: {error}");
    assert!(!error.contains("panicked"));
    assert!(!error.contains("done at:"));
}

#[test]
fn help_and_usage_errors() {
    let dir = sandbox();
    fails(&dir, &[], "--data-info");
    for (command, inline, default) in [
        ("query", "--input-text", "output_query.txt"),
        ("search", "--input-seq", "output.txt"),
    ] {
        let help = ok(&dir, &[command, "--help"]);
        for flag in [
            inline,
            "--input",
            "--print",
            "--write",
            "--outfile",
            default,
        ] {
            assert!(help.contains(flag), "{flag}: {help}");
        }
        fails(&dir, &[command], inline);
        fails(&dir, &[command, "-s", ""], inline);
        fails(&dir, &[command, "-i", "keys", "-o", "report"], "--write");
        fails(&dir, &[command, "-i", "missing", "-w"], "missing");
    }
    fails(&dir, &["query", "-s", "key", "-i", "keys"], "--input");
    fails(&dir, &["query", "-s", "key", "-q", "-a"], "--ac");
    fails(&dir, &["query", "-s", "key", "-p", "-o", "x"], "--write");
    fails(
        &dir,
        &["query", "-s", "key", "-w", "-o", "missing/"],
        "missing",
    );
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn exact_metadata_lines_modes_and_misses() {
    let dir = sandbox();
    let row = Search::query_elements_by_ac(&["S000001"])
        .remove(0)
        .unwrap();
    let line = format!(
        "ID: -300CORE\tAccession: S000001\tDescription: {}\n",
        row.de
    );
    assert_eq!(ok(&dir, &["query", "--input-text=-300CORE"]), line);
    assert_eq!(
        ok(&dir, &["query", "-q", "--input-text=-300CORE", "-p"]),
        line
    );
    assert_eq!(ok(&dir, &["query", "-a", "-s", "S000001"]), line);
    assert_eq!(
        ok(&dir, &["query", "-s", "S000001"]),
        "No result found<No.0>\n"
    );
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);

    fs::write(
        dir.path().join("keys"),
        "-300CORE\r\nmissing\r\n-300CORE\r\n",
    )
    .unwrap();
    let report = ok(
        &dir,
        &["query", "-i", "keys", "-p", "-w", "-o", "sub/report"],
    );
    assert_eq!(report, format!("{line}No result found<No.1>\n{line}"));
    assert_eq!(
        fs::read(dir.path().join("sub/report")).unwrap(),
        report.as_bytes()
    );
    assert_eq!(ok(&dir, &["query", "--ac", "-s", "S000001", "--write"]), "");
    assert_eq!(
        fs::read_to_string(dir.path().join("output_query.txt")).unwrap(),
        line
    );
}

#[test]
fn empty_files_and_legacy_directory_paths() {
    let dir = sandbox();
    fs::write(dir.path().join("empty"), "").unwrap();
    for cmd in ["query", "search"] {
        assert_eq!(ok(&dir, &[cmd, "-i", "empty"]), "");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
    assert_eq!(ok(&dir, &["search", "-i", "empty", "-w"]), "");
    assert_eq!(fs::read(dir.path().join("output.txt")).unwrap(), b"");
    for cmd in ["query", "search"] {
        fs::create_dir(dir.path().join(cmd)).unwrap();
        let args = [cmd, "-i", "empty", "--write", "--print", "--outfile", cmd];
        assert_eq!(ok(&dir, &args), "");
        let path = dir.path().join(cmd).join("output.txt");
        assert_eq!(fs::read(&path).unwrap(), b"");
        fs::write(&path, "existing").unwrap();
        fails(&dir, &args, "output.txt");
        assert_eq!(fs::read(&path).unwrap(), b"existing");
    }
}

#[test]
fn no_clobber_and_no_false_success_on_io_failure() {
    let dir = sandbox();
    let input = dir.path().join("keys");
    fs::write(&input, "-300CORE\n").unwrap();
    let existing = dir.path().join("output_query.txt");
    fs::write(&existing, "existing").unwrap();
    fails(&dir, &["query", "-i", "keys", "-w"], "output_query.txt");
    for path in ["keys", "./keys", "keys/child"] {
        fails(
            &dir,
            &["query", "-i", "keys", "-p", "-w", "-o", path],
            "keys",
        );
    }
    assert_eq!(fs::read_to_string(&input).unwrap(), "-300CORE\n");
    assert_eq!(fs::read_to_string(&existing).unwrap(), "existing");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    fs::write(dir.path().join("invalid"), [0xff]).unwrap();
    fails(&dir, &["query", "-i", "invalid"], "invalid");
    fs::write(dir.path().join("plain"), "not a record").unwrap();
    fails(&dir, &["search", "-i", "plain", "-w"], "plain");
    assert!(!dir.path().join("output.txt").exists());
}

#[test]
fn output_alias_keeps_input_intact_and_suppresses_printing() {
    let dir = sandbox();
    let input = dir.path().join("keys");
    let output = dir.path().join("alias.txt");
    fs::write(&input, b"missing\n").unwrap();
    fs::hard_link(&input, &output).unwrap();
    assert!(!ok(&dir, &["query", "-i", "keys"]).is_empty());
    let args = ["query", "-i", "keys", "-p", "-w", "-o", "alias.txt"];

    fails(&dir, &args, "alias.txt");
    assert_eq!(fs::read(&input).unwrap(), b"missing\n");
    assert_eq!(fs::read(&output).unwrap(), b"missing\n");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[test]
fn public_readers_return_errors_and_legacy_readers_still_work() {
    let dir = sandbox();
    let path = dir.path().join("input");
    assert_eq!(
        RecordDesc::try_from_file(&path).unwrap_err().kind(),
        std::io::ErrorKind::NotFound
    );
    let bad = "not a record";
    fs::write(&path, bad).unwrap();
    assert!(RecordDesc::try_from_file(&path).is_err());
    assert!(RecordDesc::try_from_reader(bad.as_bytes()).is_err());
    assert!(RecordDesc::try_from_string(bad).is_err());
    let reader = bio::io::fasta::Reader::new(bad.as_bytes());
    assert!(RecordDesc::try_from_records(reader.records()).is_err());
    fs::write(&path, "").unwrap();
    assert!(RecordDesc::try_from_file(&path).unwrap().is_empty());
    assert!(RecordDesc::from_file(path.to_str().unwrap()).is_empty());
    assert!(RecordDesc::from_reader(std::io::empty()).is_empty());
    assert!(RecordDesc::from_string("").is_empty());
    let reader = bio::io::fasta::Reader::new(std::io::empty());
    assert!(RecordDesc::from_records(reader.records()).is_empty());
}
