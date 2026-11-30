use std::fs;
use std::process::Command;
use time::{OffsetDateTime, macros::format_description};

use crate::paths::source_root;
use crate::process::run_command_output_with_timeout;

pub fn prompt_preview(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

pub fn toolchain_version_string(app_version: &str) -> String {
    let mut base = app_version.to_string();
    // Only development wrappers declare a source checkout. A standalone
    // package must never derive its own version from the caller's repository.
    if let Some(root) = source_root() {
        let version_file = root.join("VERSION");
        if let Ok(text) = fs::read_to_string(&version_file) {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                base = trimmed.to_string();
            }
        }
        let mut git_cmd = Command::new("git");
        git_cmd
            .arg("-C")
            .arg(&root)
            .args(["rev-parse", "--short", "HEAD"]);
        if let Ok(out) = run_command_output_with_timeout(git_cmd, "git rev-parse --short HEAD")
            && out.status.success()
        {
            let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !sha.is_empty() {
                return format!("{base}+{sha}");
            }
        }
    }
    base
}

pub fn make_execution_id(tool: &str) -> String {
    format!(
        "{}_{}_{}",
        utc_now_compact(),
        tool.replace(
            |c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-',
            "_"
        ),
        std::process::id()
    )
}

pub fn utc_now_iso() -> String {
    OffsetDateTime::now_utc()
        .format(&format_description!(
            "[year]-[month]-[day]T[hour]:[minute]:[second]Z"
        ))
        .expect("UTC format accepts valid timestamps")
}

pub fn utc_now_compact() -> String {
    OffsetDateTime::now_utc()
        .format(&format_description!(
            "[year][month][day]T[hour][minute][second]Z"
        ))
        .expect("compact format accepts UTC timestamps")
}

pub fn is_schema_tool(tool: &str) -> bool {
    matches!(
        tool,
        "cxcommitjson"
            | "cxcommitmsg"
            | "cxdiffsum"
            | "cxdiffsum_staged"
            | "cxnext"
            | "cxfix_run"
            | "cxrs_commitjson"
            | "cxrs_diffsum"
            | "cxrs_diffsum_staged"
            | "cxrs_next"
            | "cxrs_fix_run"
            | "commitjson"
            | "commitmsg"
            | "diffsum"
            | "diffsum-staged"
            | "next"
            | "fix-run"
    )
}

#[cfg(test)]
mod tests {
    use super::{utc_now_compact, utc_now_iso};
    use time::{OffsetDateTime, format_description::well_known::Rfc3339};

    #[test]
    fn utc_timestamp_shapes() {
        let iso = utc_now_iso();
        assert_eq!(iso.len(), 20);
        assert!(iso.ends_with('Z'));
        assert!(OffsetDateTime::parse(&iso, &Rfc3339).is_ok());

        let compact = utc_now_compact();
        assert_eq!(compact.len(), 16);
        assert!(compact.ends_with('Z'));
        assert_eq!(&compact[8..9], "T");
    }
}
