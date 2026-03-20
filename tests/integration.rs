use std::io::Write;
use std::process::{Command, Stdio};

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_is_it_paired"))
}

#[test]
fn paired_fastq() {
    let output = binary()
        .args(["tests/data/paired.fastq", "-n", "4"])
        .output()
        .expect("failed to run");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "paired");
}

#[test]
fn unpaired_fastq() {
    let output = binary()
        .args(["tests/data/unpaired.fastq", "-n", "4"])
        .output()
        .expect("failed to run");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "unpaired");
}

#[test]
fn paired_fasta() {
    let output = binary()
        .args(["tests/data/paired.fasta", "-n", "4"])
        .output()
        .expect("failed to run");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "paired");
}

#[test]
fn unpaired_fasta() {
    let output = binary()
        .args(["tests/data/unpaired.fasta", "-n", "4"])
        .output()
        .expect("failed to run");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "unpaired");
}

#[test]
fn paired_dot_suffix() {
    let output = binary()
        .args(["tests/data/paired_dot.fastq", "-n", "2"])
        .output()
        .expect("failed to run");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "paired");
}

#[test]
fn no_n_reads_whole_file() {
    // No -n flag: reads all 4 records
    let output = binary()
        .arg("tests/data/paired.fastq")
        .output()
        .expect("failed to run");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "paired");
}

#[test]
fn missing_file() {
    let output = binary()
        .arg("tests/data/nonexistent.fastq")
        .output()
        .expect("failed to run");
    assert!(!output.status.success());
}

#[test]
fn count_all_paired() {
    let output = binary()
        .args(["tests/data/paired.fastq", "-n", "4", "--count"])
        .output()
        .expect("failed to run");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "{\"paired\":4,\"unpaired\":0}"
    );
}

#[test]
fn count_all_unpaired() {
    let output = binary()
        .args(["tests/data/unpaired.fastq", "-n", "4", "--count"])
        .output()
        .expect("failed to run");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "{\"paired\":0,\"unpaired\":4}"
    );
}

#[test]
fn count_mixed() {
    let output = binary()
        .args(["tests/data/mixed.fastq", "-n", "5", "--count"])
        .output()
        .expect("failed to run");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "{\"paired\":4,\"unpaired\":1}"
    );
}

#[test]
fn count_short_flag() {
    let output = binary()
        .args(["tests/data/paired.fastq", "-n", "4", "-c"])
        .output()
        .expect("failed to run");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "{\"paired\":4,\"unpaired\":0}"
    );
}

#[test]
fn count_fasta() {
    let output = binary()
        .args(["tests/data/paired.fasta", "-n", "4", "--count"])
        .output()
        .expect("failed to run");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "{\"paired\":4,\"unpaired\":0}"
    );
}

#[test]
fn count_whole_file() {
    // No -n: reads all 5 records from mixed.fastq
    let output = binary()
        .args(["tests/data/mixed.fastq", "--count"])
        .output()
        .expect("failed to run");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "{\"paired\":4,\"unpaired\":1}"
    );
}

#[test]
fn stdin_paired() {
    let mut child = binary()
        .args(["-", "-n", "4"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("failed to spawn");

    let input = "@read1/1\nACGT\n+\nIIII\n@read1/2\nTGCA\n+\nIIII\n";
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();

    let output = child.wait_with_output().expect("failed to wait");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "paired");
}

#[test]
fn stdin_unpaired() {
    let mut child = binary()
        .args(["-", "-n", "2"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("failed to spawn");

    let input = "@readA\nACGT\n+\nIIII\n@readB\nTGCA\n+\nIIII\n";
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();

    let output = child.wait_with_output().expect("failed to wait");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "unpaired");
}

#[test]
fn stdin_count() {
    let mut child = binary()
        .args(["-", "--count"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("failed to spawn");

    let input = "@r1/1\nACGT\n+\nIIII\n@r1/2\nTGCA\n+\nIIII\n@r2\nAAAA\n+\nIIII\n";
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();

    let output = child.wait_with_output().expect("failed to wait");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "{\"paired\":2,\"unpaired\":1}"
    );
}
