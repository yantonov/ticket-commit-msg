use std::process::Command;

pub fn exec(command: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(command)
        .args(args)
        .output()
        .map_err(|err| format!("failed to execute process: {}", err))?;

    if !output.status.success() {
        return Err(format!(
            "process exited with status {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn success_returns_stdout() {
        let stdout = exec("git", &["--version"]).unwrap();
        assert!(stdout.starts_with("git version "), "got: {stdout}");
    }

    #[test]
    fn non_zero_exit_returns_status_and_stderr() {
        let err = exec("git", &["definitely-not-a-real-subcommand"]).unwrap_err();
        assert!(err.starts_with("process exited with status "), "got: {err}");
        assert!(
            err.contains("definitely-not-a-real-subcommand"),
            "got: {err}"
        );
    }

    #[test]
    fn missing_command_returns_execute_error() {
        let err = exec("ticket-commit-msg-no-such-command", &[]).unwrap_err();
        assert!(err.starts_with("failed to execute process: "), "got: {err}");
    }
}
