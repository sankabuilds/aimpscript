use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

mod transcript;

/// AIMPScript
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Transcript file path
    transcript: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();

    match transcript::parse_file(&args.transcript)? {
        transcript::Transcript::WebVtt(vtt) => {
            println!("{}", vtt.render());
        }
    }

    Ok(())
}
