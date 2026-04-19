use crate::audio::{AudioBuffer, Segment};
use crate::config::Config;
use crate::error::{Result, SilenceRemoverError};

pub fn assemble(
    source: &AudioBuffer,
    segments: &[Segment],
    config: &Config,
) -> Result<AudioBuffer> {
    if segments.is_empty() {
        return Err(SilenceRemoverError::AllSilence);
    }

    let channels = source.channels as usize;
    let crossfade_frames = if config.apply_crossfade {
        config.ms_to_frames(config.crossfade_ms, source.sample_rate)
    } else {
        0
    };

    let total_frames: usize = segments.iter().map(|s| s.len()).sum();
    let mut output_samples: Vec<f32> = Vec::with_capacity(total_frames * channels);

    for (i, segment) in segments.iter().enumerate() {
        let seg_sample_start = segment.start * channels;
        let seg_sample_end = segment.end * channels;

        if seg_sample_end > source.samples.len() {
            log::warn!(
                "Segment {:?} out of bounds (total samples: {}), clamping",
                segment,
                source.samples.len()
            );
        }
        let seg_sample_end = seg_sample_end.min(source.samples.len());
        let seg_samples = &source.samples[seg_sample_start..seg_sample_end];

        if crossfade_frames == 0 || i == 0 {
            output_samples.extend_from_slice(seg_samples);
        } else {
            let mut seg_owned = seg_samples.to_vec();

            let fade_len = (crossfade_frames * channels).min(seg_owned.len());

            let out_len = output_samples.len();

            if fade_len <= out_len {
                let start = out_len - fade_len;
                apply_fade(&mut output_samples[start..], channels, FadeDirection::Out);
            }

            // Fixed: compute the slice length first, then take the mutable slice
            let fade_slice_len = fade_len.min(seg_owned.len());
            apply_fade(
                &mut seg_owned[..fade_slice_len],
                channels,
                FadeDirection::In,
            );

            output_samples.extend_from_slice(&seg_owned);
        }
    }

    Ok(AudioBuffer::new(
        output_samples,
        source.sample_rate,
        source.channels,
        source.bit_depth,
    ))
}

#[derive(Debug, Clone, Copy)]
enum FadeDirection {
    In,
    Out,
}

fn apply_fade(samples: &mut [f32], channels: usize, direction: FadeDirection) {
    if samples.is_empty() {
        return;
    }

    let num_frames = samples.len() / channels;

    for frame in 0..num_frames {
        let t = frame as f32 / num_frames as f32;
        let gain = match direction {
            FadeDirection::In => t,
            FadeDirection::Out => 1.0 - t,
        };

        for ch in 0..channels {
            let idx = frame * channels + ch;
            if idx < samples.len() {
                samples[idx] *= gain;
            }
        }
    }
}

// Your tests remain unchanged
#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::AudioBuffer;

    fn make_audio(len_frames: usize) -> AudioBuffer {
        let samples = vec![0.5f32; len_frames];
        AudioBuffer::new(samples, 44100, 1, 16)
    }

    #[test]
    fn test_assemble_single_segment() {
        let audio = make_audio(1000);
        let segments = vec![Segment::new(100, 600)];
        let config = Config::builder()
            .apply_crossfade(false)
            .crossfade_ms(0)
            .build()
            .unwrap();

        let result = assemble(&audio, &segments, &config).unwrap();
        assert_eq!(result.num_frames(), 500);
    }

    #[test]
    fn test_assemble_multiple_segments() {
        let audio = make_audio(10000);
        let segments = vec![
            Segment::new(0, 1000),
            Segment::new(5000, 6000),
            Segment::new(8000, 9000),
        ];
        let config = Config::builder()
            .apply_crossfade(false)
            .crossfade_ms(0)
            .build()
            .unwrap();

        let result = assemble(&audio, &segments, &config).unwrap();
        assert_eq!(result.num_frames(), 3000);
    }

    #[test]
    fn test_assemble_empty_segments_returns_error() {
        let audio = make_audio(1000);
        let config = Config::builder().build().unwrap();
        let result = assemble(&audio, &[], &config);
        assert!(result.is_err());
    }

    #[test]
    fn test_fade_in() {
        let mut samples = vec![1.0f32; 100];
        apply_fade(&mut samples, 1, FadeDirection::In);
        assert!(samples[0] < 0.05);
        assert!(samples[99] > 0.9);
    }
}
