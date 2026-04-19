use std::path::Path;

use crate::audio::{AudioBuffer, AudioFormat};
use crate::error::{Result, SilenceRemoverError};

pub trait Decoder {
    fn decode(&self, path: &Path) -> Result<AudioBuffer>;
}

pub fn decoder_for_path(path: &Path) -> Result<Box<dyn Decoder>> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

    match AudioFormat::from_extension(ext) {
        Some(AudioFormat::Wav) => Ok(Box::new(WavDecoder)),
        Some(AudioFormat::Mp3) => Ok(Box::new(Mp3Decoder)),
        None => Err(SilenceRemoverError::UnsupportedFormat {
            extension: ext.to_string(),
        }),
    }
}

pub struct WavDecoder;

impl Decoder for WavDecoder {
    fn decode(&self, path: &Path) -> Result<AudioBuffer> {
        log::debug!("Decoding WAV: {}", path.display());

        let mut reader = hound::WavReader::open(path)?;
        let spec = reader.spec();

        log::debug!(
            "WAV spec: {} Hz, {} ch, {} bits, {:?}",
            spec.sample_rate,
            spec.channels,
            spec.bits_per_sample,
            spec.sample_format
        );

        let samples: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Int => {
                let max = i32::pow(2, (spec.bits_per_sample - 1) as u32) as f32;
                reader
                    .samples::<i32>()
                    .map(|s| s.map(|v| v as f32 / max))
                    .collect::<std::result::Result<Vec<_>, _>>()?
            }
            hound::SampleFormat::Float => reader
                .samples::<f32>()
                .collect::<std::result::Result<Vec<_>, _>>()?,
        };

        if samples.is_empty() {
            return Err(SilenceRemoverError::EmptyAudio);
        }

        Ok(AudioBuffer::new(
            samples,
            spec.sample_rate,
            spec.channels,
            spec.bits_per_sample,
        ))
    }
}

pub struct Mp3Decoder;

impl Decoder for Mp3Decoder {
    fn decode(&self, path: &Path) -> Result<AudioBuffer> {
        log::debug!("Decoding MP3: {}", path.display());

        let file_bytes =
            std::fs::read(path).map_err(|e| SilenceRemoverError::Mp3DecodeError(e.to_string()))?;

        let mut decoder = minimp3::Decoder::new(file_bytes.as_slice());

        let mut all_samples: Vec<f32> = Vec::new();
        let mut sample_rate = 0u32;
        let mut channels = 0u16;

        loop {
            match decoder.next_frame() {
                Ok(frame) => {
                    if sample_rate == 0 {
                        sample_rate = frame.sample_rate as u32;
                        channels = frame.channels as u16;
                    }

                    // MP3 samples are i16 — convert to f32
                    // i16 range is -32768..32767, so divide by 32768.0
                    let converted = frame.data.iter().map(|&s| s as f32 / 32768.0);
                    all_samples.extend(converted);
                }
                Err(minimp3::Error::Eof) => break,
                Err(e) => {
                    return Err(SilenceRemoverError::Mp3DecodeError(e.to_string()));
                }
            }
        }

        if all_samples.is_empty() {
            return Err(SilenceRemoverError::EmptyAudio);
        }

        Ok(AudioBuffer::new(all_samples, sample_rate, channels, 16))
    }
}
