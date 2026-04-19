use std::path::Path;
use std::time::Instant;

use indicatif::{ProgressBar, ProgressStyle};

use crate::config::Config;
use crate::decoder::decoder_for_path;
use crate::detector::detect_non_silent_segments;
use crate::encoder::{resolve_output_path, write_wav};
use crate::error::{Result, SilenceRemoverError};
use crate::processor::assemble;

#[derive(Debug)]
pub struct PipelineReport {
    pub input_duration_secs: f64,
    pub output_duration_secs: f64,
    pub silence_removed_secs: f64,
    pub segments_kept: usize,
    pub output_path: std::path::PathBuf,
    pub elapsed_ms: u128,
}

impl PipelineReport {
    pub fn reduction_percent(&self) -> f64 {
        if self.input_duration_secs == 0.0 {
            return 0.0;
        }
        (self.silence_removed_secs / self.input_duration_secs) * 100.0
    }
}

pub fn run(
    input_path: &Path,
    output_path: Option<&Path>,
    config: &Config,
) -> Result<PipelineReport> {
    let start = Instant::now();

    if !input_path.exists() {
        return Err(SilenceRemoverError::FileNotFound {
            path: input_path.display().to_string(),
        });
    }

    let output_path = resolve_output_path(input_path, output_path);

    let pb = create_progress_bar();

    pb.set_message("Decoding audio...");
    let decoder = decoder_for_path(input_path)?;
    let audio = decoder.decode(input_path)?;
    let input_duration = audio.duration_secs();

    log::info!(
        "Decoded: {:.2}s, {} Hz, {} ch",
        input_duration,
        audio.sample_rate,
        audio.channels
    );

    pb.set_message("Detecting silence...");
    let detection = detect_non_silent_segments(&audio, config);

    log::info!("Detection: {} segments found", detection.segments.len(),);

    if detection.segments.is_empty() {
        return Err(SilenceRemoverError::AllSilence);
    }

    pb.set_message("Removing silence...");
    let output_audio = assemble(&audio, &detection.segments, config)?;
    let output_duration = output_audio.duration_secs();

    log::info!("Assembled output: {:.2}s", output_duration);

    pb.set_message("Writing output file...");
    write_wav(&output_audio, &output_path)?;

    pb.finish_and_clear();

    Ok(PipelineReport {
        input_duration_secs: input_duration,
        output_duration_secs: output_duration,
        silence_removed_secs: input_duration - output_duration,
        segments_kept: detection.segments.len(),
        output_path,
        elapsed_ms: start.elapsed().as_millis(),
    })
}

fn create_progress_bar() -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::with_template("{spinner:.cyan} {msg}")
            .unwrap()
            .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]),
    );
    pb.enable_steady_tick(std::time::Duration::from_millis(80));
    pb
}
