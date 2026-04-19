use std::path::Path;

use hound::WavSpec;

use crate::audio::AudioBuffer;
use crate::error::{Result, SilenceRemoverError};

pub fn write_wav(audio: &AudioBuffer, output_path: &Path) -> Result<()> {
    log::debug!(
        "Writing WAV: {} ({} Hz, {} ch, {} frames)",
        output_path.display(),
        audio.sample_rate,
        audio.channels,
        audio.num_frames()
    );

    let spec = WavSpec {
        channels: audio.channels,
        sample_rate: audio.sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut writer = hound::WavWriter::create(output_path, spec)
        .map_err(|e| SilenceRemoverError::WriteError(e.to_string()))?;

    // Convert f32 [-1.0, 1.0] → i16 [-32768, 32767]
    // We clamp first to avoid overflow on any samples slightly above 1.0
    for &sample in &audio.samples {
        let clamped = sample.clamp(-1.0, 1.0);
        let as_i16 = (clamped * 32767.0) as i16;
        writer
            .write_sample(as_i16)
            .map_err(|e| SilenceRemoverError::WriteError(e.to_string()))?;
    }

    writer
        .finalize()
        .map_err(|e| SilenceRemoverError::WriteError(e.to_string()))?;

    log::debug!("WAV written successfully.");
    Ok(())
}

pub fn resolve_output_path(input: &Path, output: Option<&Path>) -> std::path::PathBuf {
    if let Some(out) = output {
        return out.to_path_buf();
    }

    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");

    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    parent.join(format!("{}_no_silence.wav", stem))
}
