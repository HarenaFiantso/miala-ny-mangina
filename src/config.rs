use crate::error::{Result, SilenceRemoverError};

#[derive(Debug, Clone)]
pub struct Config {
    /// RMS amplitude threshold below which audio is considered silent.
    /// Range: [0.0, 1.0]. Default: 0.01 (about -40 dB).
    /// Lower = more sensitive (removes more). Higher = less sensitive.
    pub threshold: f32,

    /// Size of the analysis window in milliseconds.
    /// Analyse RMS energy in chunks of this size.
    /// Default: 20ms (standard in speech processing)
    pub window_ms: u32,

    /// Minimum silence duration to remove (milliseconds).
    /// Silences shorter than this are kept to avoid choppy output.
    /// Default: 300ms
    pub min_silence_ms: u32,

    /// Padding to keep around non-silent segments (milliseconds).
    /// Prevents cutting off the natural attack/decay of sounds.
    /// Default: 50ms
    pub padding_ms: u32,

    /// Whether to apply a short fade in/out at segment boundaries
    /// to avoid clicks from abrupt cuts.
    pub apply_crossfade: bool,

    /// Crossfade duration in milliseconds (if apply_crossfade is true)
    pub crossfade_ms: u32,
}

impl Config {
    pub fn builder() -> ConfigBuilder {
        ConfigBuilder::default()
    }

    pub fn ms_to_frames(&self, ms: u32, sample_rate: u32) -> usize {
        (ms as f64 * sample_rate as f64 / 1000.0) as usize
    }
}

#[derive(Debug)]
pub struct ConfigBuilder {
    threshold: f32,
    window_ms: u32,
    min_silence_ms: u32,
    padding_ms: u32,
    apply_crossfade: bool,
    crossfade_ms: u32,
}

impl Default for ConfigBuilder {
    fn default() -> Self {
        Self {
            threshold: 0.01,
            window_ms: 20,
            min_silence_ms: 300,
            padding_ms: 50,
            apply_crossfade: true,
            crossfade_ms: 10,
        }
    }
}

impl ConfigBuilder {
    pub fn threshold(mut self, v: f32) -> Self {
        self.threshold = v;
        self
    }

    pub fn window_ms(mut self, v: u32) -> Self {
        self.window_ms = v;
        self
    }

    pub fn min_silence_ms(mut self, v: u32) -> Self {
        self.min_silence_ms = v;
        self
    }

    pub fn padding_ms(mut self, v: u32) -> Self {
        self.padding_ms = v;
        self
    }

    pub fn apply_crossfade(mut self, v: bool) -> Self {
        self.apply_crossfade = v;
        self
    }

    pub fn crossfade_ms(mut self, v: u32) -> Self {
        self.crossfade_ms = v;
        self
    }

    pub fn build(self) -> Result<Config> {
        if !(0.0..=1.0).contains(&self.threshold) {
            return Err(SilenceRemoverError::InvalidConfig(format!(
                "threshold must be in [0.0, 1.0], got {}",
                self.threshold
            )));
        }
        if self.window_ms == 0 {
            return Err(SilenceRemoverError::InvalidConfig(
                "window_ms must be > 0".into(),
            ));
        }
        if self.crossfade_ms > self.padding_ms {
            return Err(SilenceRemoverError::InvalidConfig(
                "crossfade_ms must be <= padding_ms".into(),
            ));
        }

        Ok(Config {
            threshold: self.threshold,
            window_ms: self.window_ms,
            min_silence_ms: self.min_silence_ms,
            padding_ms: self.padding_ms,
            apply_crossfade: self.apply_crossfade,
            crossfade_ms: self.crossfade_ms,
        })
    }
}
