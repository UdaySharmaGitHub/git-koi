// Tests for the "Update the README line" bash step in action.yml.
// The script is copied here verbatim; keep both in sync when editing action.yml.
// These tests require bash and awk, so they only run on Unix.

#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const README_UPDATE_SCRIPT: &str = r#"
export KOI_LINE=$(cat "$KOI_OUTPUT_DIR/koi-line.txt")
if ! awk '
  $0 == "<!-- koi-line:start -->" { start=NR }
  $0 == "<!-- koi-line:end -->"   { end=NR }
  END {
    if (!start) { print "missing <!-- koi-line:start --> marker" > "/dev/stderr"; exit 1 }
    if (!end)   { print "missing <!-- koi-line:end --> marker" > "/dev/stderr"; exit 1 }
    if (end <= start) { print "<!-- koi-line:end --> must come after <!-- koi-line:start -->" > "/dev/stderr"; exit 1 }
  }
' "$KOI_README_PATH"; then
  exit 1
fi
awk '
  $0 == "<!-- koi-line:start -->" { print; in_section=1; print ENVIRON["KOI_LINE"]; next }
  $0 == "<!-- koi-line:end -->"   { in_section=0 }
  !in_section { print }
' "$KOI_README_PATH" > "$KOI_README_PATH.tmp" \
  && mv "$KOI_README_PATH.tmp" "$KOI_README_PATH"
"#;

#[test]
fn readme_update_inserts_the_koi_line_between_the_markers() {
    let dir = fresh_directory("readme-happy");
    let readme = dir.join("README.md");
    fs::write(
        &readme,
        "# Profile\n<!-- koi-line:start -->\n<!-- koi-line:end -->\nMore text\n",
    )
    .unwrap();
    fs::write(dir.join("koi-line.txt"), "Cruising today · 5,212 contributions\n").unwrap();

    let output = run_readme_update(&readme, &dir);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(&readme).unwrap(),
        "# Profile\n<!-- koi-line:start -->\nCruising today · 5,212 contributions\n<!-- koi-line:end -->\nMore text\n"
    );
}

#[test]
fn readme_update_replaces_the_previous_line_on_a_second_run() {
    let dir = fresh_directory("readme-replace");
    let readme = dir.join("README.md");
    fs::write(
        &readme,
        "<!-- koi-line:start -->\nResting today · 100 contributions\n<!-- koi-line:end -->\n",
    )
    .unwrap();
    fs::write(dir.join("koi-line.txt"), "Cruising today · 101 contributions\n").unwrap();

    let output = run_readme_update(&readme, &dir);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        fs::read_to_string(&readme).unwrap(),
        "<!-- koi-line:start -->\nCruising today · 101 contributions\n<!-- koi-line:end -->\n"
    );
}

#[test]
fn readme_update_fails_and_leaves_the_readme_untouched_without_a_start_marker() {
    let dir = fresh_directory("readme-no-start");
    let readme = dir.join("README.md");
    let original = "# Profile\n<!-- koi-line:end -->\n";
    fs::write(&readme, original).unwrap();
    fs::write(dir.join("koi-line.txt"), "Cruising today · 5,212 contributions\n").unwrap();

    let output = run_readme_update(&readme, &dir);
    assert_ne!(output.status.code(), Some(0));
    assert_eq!(fs::read_to_string(&readme).unwrap(), original);
}

#[test]
fn readme_update_fails_and_leaves_the_readme_untouched_without_an_end_marker() {
    let dir = fresh_directory("readme-no-end");
    let readme = dir.join("README.md");
    let original = "# Profile\n<!-- koi-line:start -->\n";
    fs::write(&readme, original).unwrap();
    fs::write(dir.join("koi-line.txt"), "Cruising today · 5,212 contributions\n").unwrap();

    let output = run_readme_update(&readme, &dir);
    assert_ne!(output.status.code(), Some(0));
    assert_eq!(fs::read_to_string(&readme).unwrap(), original);
}

#[test]
fn readme_update_fails_and_leaves_the_readme_untouched_when_end_comes_before_start() {
    let dir = fresh_directory("readme-reversed");
    let readme = dir.join("README.md");
    let original = "<!-- koi-line:end -->\n<!-- koi-line:start -->\n";
    fs::write(&readme, original).unwrap();
    fs::write(dir.join("koi-line.txt"), "Cruising today · 5,212 contributions\n").unwrap();

    let output = run_readme_update(&readme, &dir);
    assert_ne!(output.status.code(), Some(0));
    assert_eq!(fs::read_to_string(&readme).unwrap(), original);
}

#[test]
fn readme_update_does_not_match_markers_inside_inline_code() {
    let dir = fresh_directory("readme-inline-code");
    let readme = dir.join("README.md");
    // Markers appear only inside backticks, not as bare whole lines.
    let original =
        "Add `<!-- koi-line:start -->` and `<!-- koi-line:end -->` to your README.\n";
    fs::write(&readme, original).unwrap();
    fs::write(dir.join("koi-line.txt"), "Cruising today · 5,212 contributions\n").unwrap();

    let output = run_readme_update(&readme, &dir);
    assert_ne!(output.status.code(), Some(0));
    assert_eq!(fs::read_to_string(&readme).unwrap(), original);
}

fn fresh_directory(directory_name: &str) -> PathBuf {
    let directory_path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(directory_name);
    let _ = fs::remove_dir_all(&directory_path);
    fs::create_dir_all(&directory_path).unwrap();
    directory_path
}

fn run_readme_update(readme_path: &Path, output_dir: &Path) -> Output {
    Command::new("bash")
        .args(["-c", README_UPDATE_SCRIPT])
        .env("KOI_README_PATH", readme_path)
        .env("KOI_OUTPUT_DIR", output_dir)
        .output()
        .unwrap()
}
