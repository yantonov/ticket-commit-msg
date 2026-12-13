use crate::{GIT_CONFIG_PREFIX_PARAM, process};
use std::env;
use std::path::{Path, PathBuf};

pub const TICKET_PREFIX_ENV_VAR: &str = "TICKET_PREFIX";
pub const VALIDATE_FLAG: &str = "--validate";

pub enum Command {
    ShowUsage,
    // The branch is optional so that a missing argument can be reported as a
    // run time error instead of silently falling back to the usage screen.
    ValidateBranch(Option<String>),
    PatchCommitMsg,
}

pub struct Environment {
    executable: String,
    command: Command,
    commit_msg_tmp_file: Option<String>,
    prefix: Option<String>,
}

impl Environment {
    pub fn commit_msg_file(&self) -> Result<PathBuf, String> {
        if self.commit_msg_tmp_file.is_none() {
            Err("Commit message temporary file should be passed as first argument".to_string())
        } else {
            Ok(Path::new(self.commit_msg_tmp_file.as_deref().unwrap())
                .canonicalize()
                .map_err(|e| format!("Cannot resolve commit message file path: {}", e))?)
        }
    }

    pub fn executable_name(&self) -> String {
        Path::new(&self.executable)
            .file_name()
            .expect("Fail to get executable file name")
            .to_str()
            .expect("Fail to convert executable file name to string")
            .to_string()
    }

    pub fn prefix(&self) -> Option<String> {
        self.prefix.clone()
    }

    pub fn command(&self) -> &Command {
        &self.command
    }
}

pub fn system_environment() -> Result<Environment, String> {
    let args: Vec<String> = env::args().collect();
    let ticket_prefix_from_config = match process::exec("git", &["config", GIT_CONFIG_PREFIX_PARAM])
    {
        Ok(prefix) => {
            if !prefix.trim().is_empty() {
                Some(prefix)
            } else {
                None
            }
        }
        Err(_) => None,
    };
    let ticket_prefix_from_env = env::var(TICKET_PREFIX_ENV_VAR).ok();

    let arg1 = args.get(1);
    // git always passes an existing path as the first argument, so a flag that
    // happens to name a real file is still treated as a commit message file.
    let names_an_existing_file = arg1.is_some_and(|a| Path::new(a).exists());
    let command = match arg1.map(String::as_str) {
        None => Command::ShowUsage,
        Some(_) if names_an_existing_file => Command::PatchCommitMsg,
        Some("--help") | Some("-h") => Command::ShowUsage,
        Some(VALIDATE_FLAG) => Command::ValidateBranch(args.get(2).cloned()),
        Some(_) => Command::PatchCommitMsg,
    };

    Ok(Environment {
        executable: args.first().expect("executable is not defined").to_string(),
        command,
        commit_msg_tmp_file: arg1.cloned(),
        prefix: ticket_prefix_from_config.or(ticket_prefix_from_env),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn environment(command: Command) -> Environment {
        Environment {
            executable: "/usr/local/bin/ticket-commit-msg".to_string(),
            command,
            commit_msg_tmp_file: None,
            prefix: None,
        }
    }

    #[test]
    fn commit_msg_file_canonicalises_the_path() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("COMMIT_EDITMSG");
        fs::write(&path, "Test commit").unwrap();
        let mut env = environment(Command::PatchCommitMsg);
        env.commit_msg_tmp_file = Some(path.to_str().unwrap().to_string());

        assert_eq!(path.canonicalize().unwrap(), env.commit_msg_file().unwrap());
    }

    #[test]
    fn commit_msg_file_without_a_path_is_an_error() {
        let env = environment(Command::ShowUsage);

        assert_eq!(
            "Commit message temporary file should be passed as first argument",
            env.commit_msg_file().unwrap_err()
        );
    }

    #[test]
    fn executable_name_is_the_last_component_of_the_path() {
        let mut env = environment(Command::ShowUsage);
        env.executable = "some/dir/ticket-commit-msg.exe".to_string();

        assert_eq!("ticket-commit-msg.exe", env.executable_name());
    }

    #[test]
    fn prefix_returns_what_was_set() {
        let mut env = environment(Command::ShowUsage);
        assert_eq!(None, env.prefix());

        env.prefix = Some("JIRA: ".to_string());
        assert_eq!(Some("JIRA: ".to_string()), env.prefix());
    }

    #[test]
    fn command_returns_what_was_set() {
        let env = environment(Command::ValidateBranch(Some("QUEUE-123".to_string())));

        assert!(matches!(
            env.command(),
            Command::ValidateBranch(Some(branch)) if branch == "QUEUE-123"
        ));
    }
}
