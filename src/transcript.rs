use anyhow::{Context, Result};
use std::{fs, path::PathBuf, time::Duration};
use subtp::vtt::{VttBlock, WebVtt};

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

impl Transcript {
    pub fn get_cue(&self, position: u64) -> Option<VttBlock> {
        let position = Duration::from_millis(position);

        let Transcript::WebVtt(vtt) = self;

        let cue: Vec<_> = vtt
            .blocks
            .iter()
            .filter(|b| {
                if let VttBlock::Que(q) = b {
                    Into::<Duration>::into(q.timings.start) < position
                } else {
                    false
                }
            })
            .collect();

        Some((*cue.last()?).clone())
    }
}
