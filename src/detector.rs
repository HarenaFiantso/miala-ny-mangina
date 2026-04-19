use crate::audio::{AudioBuffer, Segment};
use crate::config::Config;

#[derive(Debug)]
pub struct DetectionResult {
    pub segments: Vec<Segment>,
}

pub fn detect_non_silent_segments(audio: &AudioBuffer, config: &Config) -> DetectionResult {
    let sample_rate = audio.sample_rate;
    let channels = audio.channels as usize;

    let window_frames = config.ms_to_frames(config.window_ms, sample_rate).max(1);
    let min_silence_frames = config.ms_to_frames(config.min_silence_ms, sample_rate);
    let padding_frames = config.ms_to_frames(config.padding_ms, sample_rate);

    let total_frames = audio.num_frames();

    let window_labels: Vec<bool> = audio
        .samples
        .chunks(window_frames * channels)
        .map(|window| rms(window) >= config.threshold)
        .collect();
    // window_labels[i] = true  → window i is "active" (non-silent)
    // window_labels[i] = false → window i is "silent"

    let mut frame_active = vec![false; total_frames];
    for (win_idx, &is_active) in window_labels.iter().enumerate() {
        let start = win_idx * window_frames;
        let end = (start + window_frames).min(total_frames);
        for f in start..end {
            frame_active[f] = is_active;
        }
    }

    let raw_segments = find_contiguous_runs(&frame_active, true, total_frames);

    let merged = merge_close_segments(raw_segments, min_silence_frames, total_frames);

    let padded: Vec<Segment> = merged
        .into_iter()
        .map(|seg| {
            Segment::new(
                seg.start.saturating_sub(padding_frames),
                (seg.end + padding_frames).min(total_frames),
            )
        })
        .collect();

    let final_segments = merge_overlapping(padded);

    DetectionResult {
        segments: final_segments,
    }
}

#[inline]
fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum_sq: f32 = samples.iter().map(|&s| s * s).sum();
    (sum_sq / samples.len() as f32).sqrt()
}

fn find_contiguous_runs(flags: &[bool], target: bool, total: usize) -> Vec<Segment> {
    let mut segments = Vec::new();
    let mut in_run = false;
    let mut run_start = 0;

    for (i, &flag) in flags.iter().enumerate() {
        match (in_run, flag == target) {
            (false, true) => {
                in_run = true;
                run_start = i;
            }
            (true, false) => {
                segments.push(Segment::new(run_start, i));
                in_run = false;
            }
            _ => {}
        }
    }

    if in_run {
        segments.push(Segment::new(run_start, total));
    }

    segments
}

fn merge_close_segments(
    mut segments: Vec<Segment>,
    min_gap: usize,
    total_frames: usize,
) -> Vec<Segment> {
    if segments.is_empty() {
        return segments;
    }

    let mut merged: Vec<Segment> = Vec::new();
    let mut iter = segments.drain(..);
    let mut current = iter.next().unwrap();

    for next in iter {
        let gap = next.start.saturating_sub(current.end);
        if gap <= min_gap {
            current.end = next.end;
        } else {
            merged.push(current);
            current = next;
        }
    }
    merged.push(current);

    for seg in &mut merged {
        seg.end = seg.end.min(total_frames);
    }

    merged
}

fn merge_overlapping(mut segments: Vec<Segment>) -> Vec<Segment> {
    if segments.len() <= 1 {
        return segments;
    }

    segments.sort_by_key(|s| s.start);

    let mut result: Vec<Segment> = Vec::new();
    let mut iter = segments.into_iter();
    let mut current = iter.next().unwrap();

    for next in iter {
        if next.start <= current.end {
            current.end = current.end.max(next.end);
        } else {
            result.push(current);
            current = next;
        }
    }
    result.push(current);

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rms_silence() {
        let samples = vec![0.0f32; 100];
        assert_eq!(rms(&samples), 0.0);
    }

    #[test]
    fn test_rms_full_scale() {
        let samples = vec![1.0f32; 100];
        assert!((rms(&samples) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_rms_sine_wave() {
        use std::f32::consts::PI;
        let samples: Vec<f32> = (0..44100)
            .map(|i| (2.0 * PI * 440.0 * i as f32 / 44100.0).sin())
            .collect();
        let r = rms(&samples);
        assert!((r - 0.707).abs() < 0.01, "Expected ~0.707, got {}", r);
    }

    #[test]
    fn test_merge_close_segments() {
        let segs = vec![
            Segment::new(0, 100),
            Segment::new(110, 200), // gap = 10 frames
            Segment::new(500, 600),
        ];

        let merged = merge_close_segments(segs, 20, 1000);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0], Segment::new(0, 200));
        assert_eq!(merged[1], Segment::new(500, 600));
    }

    #[test]
    fn test_detect_simple_silence() {
        let sample_rate = 16000u32;
        let silence: Vec<f32> = vec![0.0; 8000];
        let tone: Vec<f32> = (0..8000)
            .map(|i| (2.0 * std::f32::consts::PI * 440.0 * i as f32 / 16000.0).sin() * 0.5)
            .collect();
        let samples = [silence, tone].concat();

        let audio = AudioBuffer::new(samples, sample_rate, 1, 16);
        let config = Config::builder()
            .threshold(0.01)
            .window_ms(20)
            .min_silence_ms(200)
            .padding_ms(0)
            .apply_crossfade(false)
            .crossfade_ms(0)
            .build()
            .unwrap();

        let result = detect_non_silent_segments(&audio, &config);
        assert!(!result.segments.is_empty(), "Should find the tone segment");
        assert!(
            result.silence_ratio() > 0.3,
            "Should detect significant silence"
        );
    }
}
