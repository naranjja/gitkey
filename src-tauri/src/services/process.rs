use crate::error::{AppError, AppResult};
use crate::services::paths::resolve_tool;
use std::path::Path;
use std::process::Output;

pub fn run_tool(tool: &str, args: &[&str]) -> AppResult<Output> {
    let path = resolve_tool(tool)?;
    let output = std::process::Command::new(&path)
        .args(args)
        .output()
        .map_err(|e| AppError::msg(format!("Failed to run {tool}: {e}")))?;
    Ok(output)
}

pub fn run_tool_in_dir(tool: &str, args: &[&str], cwd: &Path) -> AppResult<Output> {
    let path = resolve_tool(tool)?;
    let output = std::process::Command::new(&path)
        .args(args)
        .current_dir(cwd)
        .output()
        .map_err(|e| AppError::msg(format!("Failed to run {tool}: {e}")))?;
    Ok(output)
}

pub fn tool_version(tool: &str, version_args: &[&str]) -> Option<String> {
    run_tool(tool, version_args)
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            run_tool(tool, version_args).ok().and_then(|o| {
                let stderr = String::from_utf8_lossy(&o.stderr).trim().to_string();
                if stderr.is_empty() {
                    None
                } else {
                    Some(stderr)
                }
            })
        })
}

pub fn combined_output(output: &Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if stdout.is_empty() {
        stderr.to_string()
    } else if stderr.is_empty() {
        stdout.to_string()
    } else {
        format!("{stdout}\n{stderr}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combined_output_merges_streams() {
        let output = Output {
            status: std::process::Command::new("cmd")
                .args(["/C", "exit", "0"])
                .status()
                .unwrap(),
            stdout: b"out".to_vec(),
            stderr: b"err".to_vec(),
        };
        assert!(combined_output(&output).contains("out"));
        assert!(combined_output(&output).contains("err"));
    }
}
