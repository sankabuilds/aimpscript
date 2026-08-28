use anyhow::{Context, Result};
use std::{fs, path::PathBuf};
use subtp::vtt::WebVtt;

pub enum Transcript {
    WebVtt(WebVtt),
}

pub fn parse_file(file_path: &PathBuf) -> Result<Transcript> {
    let file_content =
        fs::read_to_string(file_path).context("failed to read the transcript file")?;

    let web_vtt = WebVtt::parse(&file_content)
        .context("WebVtt error: failed to parse the transcript content")?;

    Ok(Transcript::WebVtt(web_vtt))
}
