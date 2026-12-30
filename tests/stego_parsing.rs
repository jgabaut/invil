use std::path::PathBuf;
use std::process::Command;

fn example_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("stego-examples")
        .join(name)
}

fn run_invil_linter(extra_flags: &[&str], file_name: &str) -> bool {
    let bin = env!("CARGO_BIN_EXE_invil");
    let status = Command::new(bin)
        .arg("-q")
        .arg("-x")
        .arg(example_path(file_name))
        .args(extra_flags)
        .status()
        .expect("failed to execute invil binary");
    status.success()
}

#[test]
fn cli_lint_stego_examples() {
    assert!(run_invil_linter(&["-l"], "good.stego"));
    assert!(run_invil_linter(&["-l"], "lock.stego"));
    assert!(!run_invil_linter(&["-l"], "bad.stego"));
}

#[test]
fn cli_parse_stego_examples() {
    assert!(run_invil_linter(&[], "good.stego"));
    assert!(run_invil_linter(&[], "lock.stego"));
    assert!(!run_invil_linter(&[], "bad.stego"));
}

#[test]
fn cli_lex_stego_examples() {
    assert!(run_invil_linter(&["-L"], "good.stego"));
    assert!(run_invil_linter(&["-L"], "lock.stego"));
    assert!(!run_invil_linter(&["-L"], "bad.stego"));
}
