mod audio;
mod config;
mod decoder;
mod detector;
mod encoder;
mod error;
mod pipeline;
mod processor;

use std::path::PathBuf;
use std::process;

use clap::Parser;
use config::Config;
use pipeline::run;

#[derive(Parser, Debug)]
#[command(
    name = "mnm",
    author,
    version,
    about = "Remove silence from audio files (WAV/MP3)",
    long_about = "
Miala ny mangina analyses your audio file, detects silent sections,
and outputs a new file with those sections removed.
 
EXAMPLES:
  mnm podcast.mp3
  mnm interview.wav --output clean.wav
  mnm lecture.mp3 --threshold 0.02 --min-silence-ms 500
  mnm piano.wav --no-crossfade --padding-ms 100
"
)]
struct Cli {
    /// Input audio file (WAV or MP3)
    #[arg(value_name = "INPUT")]
    input: PathBuf,

    /// Output file (auto-detected from extension if not provided)
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,

    /// Silence threshold: RMS energy below this is silent [0.0–1.0]
    /// Lower = more sensitive (removes quiet sounds too)
    /// Higher = only removes near-total silence
    #[arg(long, default_value = "0.01", value_name = "FLOAT")]
    threshold: f32,

    /// Analysis window size in milliseconds
    #[arg(long, default_value = "20", value_name = "MS")]
    window_ms: u32,

    /// Minimum silence duration to remove (milliseconds)
    /// Silences shorter than this are kept to preserve natural rhythm
    #[arg(long, default_value = "300", value_name = "MS")]
    min_silence_ms: u32,

    /// Padding to keep around non-silent segments (milliseconds)
    /// Prevents clipping the natural attack/decay of sounds
    #[arg(long, default_value = "50", value_name = "MS")]
    padding_ms: u32,

    /// Disable crossfade at cut boundaries
    /// By default, a short fade prevents audible clicks
    #[arg(long = "no-crossfade")]
    no_crossfade: bool,

    /// Crossfade duration in milliseconds
    #[arg(long, default_value = "10", value_name = "MS")]
    crossfade_ms: u32,

    /// Enable verbose logging (set RUST_LOG=debug for more detail)
    #[arg(short, long)]
    verbose: bool,
}

fn main() {
    let cli = Cli::parse();

    let log_level = if cli.verbose { "info" } else { "warn" };
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(log_level)).init();

    let config = Config::builder()
        .threshold(cli.threshold)
        .window_ms(cli.window_ms)
        .min_silence_ms(cli.min_silence_ms)
        .padding_ms(cli.padding_ms)
        .apply_crossfade(!cli.no_crossfade)
        .crossfade_ms(cli.crossfade_ms)
        .build()
        .unwrap_or_else(|e| {
            eprintln!("Invalid configuration: {}", e);
            process::exit(1);
        });

    if cli.verbose {
        println!("Settings:");
        println!("   Threshold:       {}", cli.threshold);
        println!("   Window:          {} ms", cli.window_ms);
        println!("   Min silence:     {} ms", cli.min_silence_ms);
        println!("   Padding:         {} ms", cli.padding_ms);
        println!("   Crossfade:       {}", !cli.no_crossfade);
        println!("   Crossfade len:   {} ms", cli.crossfade_ms);
        println!();
    }

    println!("Processing: {}", cli.input.display());

    let report = run(&cli.input, cli.output.as_deref(), &config).unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        process::exit(1);
    });

    print_report(&report);
}

fn print_report(report: &pipeline::PipelineReport) {
    println!();
    println!("Done! Results:");
    println!("   Input duration:   {:.2}s", report.input_duration_secs);
    println!("   Output duration:  {:.2}s", report.output_duration_secs);
    println!(
        "   Silence removed:  {:.2}s ({:.1}%)",
        report.silence_removed_secs,
        report.reduction_percent()
    );
    println!("   Segments kept:    {}", report.segments_kept);
    println!("   Processing time:  {}ms", report.elapsed_ms);
    println!("   Output file:      {}", report.output_path.display());
    println!();
}
