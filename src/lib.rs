use anyhow::{Result, ensure};
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use serde::Serialize;

#[derive(Debug, Parser)]
#[command(author, version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Print a greeting.
    Greet {
        /// Name to greet.
        #[arg(short, long, default_value = "world")]
        name: String,

        /// Output format.
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
    },

    /// Generate shell completion scripts.
    Completions {
        /// Shell to generate completions for.
        shell: Shell,
    },

    /// Generate a manual page.
    Man,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
}

#[derive(Debug, Serialize)]
struct Greeting<'a> {
    message: String,
    name: &'a str,
}

pub fn run(cli: Cli) -> Result<String> {
    match cli.command {
        Command::Greet { name, format } => greet(&name, format),
        Command::Completions { shell } => completions(shell),
        Command::Man => man_page(),
    }
}

pub fn greet(name: &str, format: OutputFormat) -> Result<String> {
    let name = name.trim();
    ensure!(!name.is_empty(), "name cannot be empty");

    let greeting = Greeting {
        message: format!("Hello, {name}!"),
        name,
    };

    match format {
        OutputFormat::Text => Ok(greeting.message),
        OutputFormat::Json => Ok(serde_json::to_string_pretty(&greeting)?),
    }
}

pub fn completions(shell: Shell) -> Result<String> {
    let mut command = Cli::command();
    let name = command.get_name().to_owned();
    let mut buffer = Vec::new();

    clap_complete::generate(shell, &mut command, name, &mut buffer);

    Ok(String::from_utf8(buffer)?)
}

pub fn man_page() -> Result<String> {
    let command = Cli::command();
    let man = clap_mangen::Man::new(command);
    let mut buffer = Vec::new();

    man.render(&mut buffer)?;

    Ok(String::from_utf8(buffer)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_name_as_text() {
        let output = greet("Kota", OutputFormat::Text).unwrap();
        assert_eq!(output, "Hello, Kota!");
    }

    #[test]
    fn rejects_empty_name() {
        let error = greet("  ", OutputFormat::Text).unwrap_err();
        assert_eq!(error.to_string(), "name cannot be empty");
    }

    #[test]
    fn json_snapshot_is_stable() {
        let output = greet("Kota", OutputFormat::Json).unwrap();

        insta::assert_snapshot!(output, @r###"
        {
          "message": "Hello, Kota!",
          "name": "Kota"
        }
        "###);
    }

    #[test]
    fn generates_bash_completions() {
        let output = completions(Shell::Bash).unwrap();
        let function_name = format!("_{}", env!("CARGO_PKG_NAME"));

        assert!(output.contains(&function_name));
    }

    #[test]
    fn generates_man_page() {
        let output = man_page().unwrap();
        let package_name = env!("CARGO_PKG_NAME");
        let escaped_name = package_name.replace('-', "\\-");

        assert!(output.contains(&format!(".TH {package_name}")));
        assert!(output.contains(&escaped_name));
    }
}
