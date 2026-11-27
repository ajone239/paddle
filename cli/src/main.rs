use std::{cell::RefCell, fs::read_to_string, path::PathBuf, rc::Rc};

use anyhow::{Result, anyhow};
use clap::Parser;

use paddle::repl::run_repl;
use paddle_core::{
    cursor::{Cursor, display_result},
    env::Env,
    lexer,
    span::intern,
};

const LOGO: &str = r#"    ____            __    ____
   / __ \____ _____/ /___/ / /__
  / /_/ / __ `/ __  / __  / / _ \
 / ____/ /_/ / /_/ / /_/ / /  __/
/_/    \__,_/\__,_/\__,_/_/\___/
"#;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Specify the file to run
    file: Option<PathBuf>,

    /// Runs the repl
    #[arg(short, long)]
    repl: bool,

    /// Provide a string for quick running
    #[arg(short, long)]
    clause: Option<String>,

    /// Disable macro pre-expansion
    #[arg(short, long)]
    disable_pre_macro: bool,

    /// Skips std-lib
    #[arg(short, long)]
    no_std: bool,

    /// Display the logo
    #[arg(short, long)]
    logo: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.logo {
        println!("{LOGO}");
        return Ok(());
    }

    let preexpand_macros = !cli.disable_pre_macro;

    let env = if !cli.no_std {
        Env::with_stdlib(preexpand_macros)?
    } else {
        Rc::new(RefCell::new(Env::new(preexpand_macros)))
    };

    if let Some(clause) = cli.clause.clone() {
        let file_id = intern("CLI_CLAUSE".to_string());
        let lexed = lexer::lex(&clause, file_id);

        let cursor = Cursor::new(&lexed, env.clone());

        for r in cursor {
            display_result(r);
        }
    }

    if let Some(file_path) = cli.file.clone() {
        let file_str = file_path
            .to_str()
            .ok_or(anyhow!(format!("Bad file {:?}", file_path)))?
            .to_owned();
        let file_id = intern(file_str);

        let contents = read_to_string(file_path)?;
        let lexed = lexer::lex(&contents, file_id);

        let cursor = Cursor::new(&lexed, env.clone());

        for r in cursor {
            display_result(r);
        }
    }

    if cli.repl || (cli.file.is_none() && cli.clause.is_none()) {
        run_repl(env)?
    }

    Ok(())
}
