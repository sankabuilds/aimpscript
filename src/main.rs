use anyhow::Result;
use clap::Parser;
use console::Term;
use std::{path::PathBuf, thread::sleep, time::Duration};
use subtp::vtt::VttBlock;

mod fluke;
mod transcript;

use fluke::ping;

/// AIMPScript
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Transcript file path
    transcript: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let transcript = transcript::parse_file(&args.transcript)?;
    let term = Term::stdout();
    term.clear_screen()?;

    let mut last_line = String::new();

    loop {
        let state = ping()?;

        let VttBlock::Que(cue) = transcript.get_cue(state.position as u64).unwrap() else {
            todo!()
        };

        let current_line = cue.payload.join(" ");

        if current_line == last_line {
            sleep(Duration::from_millis(500));
            continue;
        }
        term.clear_screen()?;

        term.write_line(&current_line)?;

        last_line = current_line;
        sleep(Duration::from_millis(500));
    }
}
