use anyhow::Result;
use clap::CommandFactory;
use clap_complete::Shell;
use std::io;

use crate::cli::Cli;

pub fn run(shell: Shell) -> Result<()> {
    let mut cmd = Cli::command();
    clap_complete::generate(shell, &mut cmd, "dock", &mut io::stdout());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn generate_to_string(shell: Shell) -> String {
        let mut cmd = Cli::command();
        let mut buf = Vec::new();
        clap_complete::generate(shell, &mut cmd, "dock", &mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    }

    #[test]
    fn generates_completions_for_all_supported_shells() {
        for shell in [Shell::Bash, Shell::Zsh, Shell::Fish, Shell::PowerShell] {
            let script = generate_to_string(shell);
            assert!(
                !script.trim().is_empty(),
                "completion script for {shell:?} should not be empty"
            );
            assert!(
                script.contains("dock"),
                "completion script for {shell:?} should reference `dock`"
            );
        }
    }
}
