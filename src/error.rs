use thiserror::Error;

#[derive(Error, Debug)]
pub enum SilenceRemoverError {
    #[error("File not found: {path}")]
    FileNotFound { path: String },

    #[error("Unsupported audio format: '{extension}'. Supported: wav, mp3")]
    UnsupportedFormat { extension: String },

    #[error("Failed to decode WAV file: {0}")]
    WavDecodeError(#[from] hound::Error),

    #[error("Failed to decode MP3 file: {0}")]
    Mp3DecodeError(String),

    #[error("Audio has no samples — is the file empty?")]
    EmptyAudio,

    #[error("All audio was detected as silence. Try lowering --threshold.")]
    AllSilence,

    #[error("Failed to write output file: {0}")]
    WriteError(String),

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
}

pub type Result<T> = std::result::Result<T, SilenceRemoverError>;
