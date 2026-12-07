use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use mhs5200::{Generator, SerialTransport, Settings, ThreadDelay, apply};

#[derive(Parser)]
#[command(about = "Apply an MHS-5200 TOML snapshot and optional sequence, then exit.")]
struct Args {
    /// Settings file to push to the generator.
    #[arg(long)]
    config: PathBuf,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("mhs5200-apply: {err}");
            ExitCode::from(1)
        }
    }
}

fn run() -> Result<(), mhs5200::Error> {
    let args = Args::parse();
    let settings = Settings::from_path(&args.config)?;
    let transport = SerialTransport::open(&settings.device.port)?;
    let mut generator = Generator::new(transport);
    apply(&mut generator, &settings, &mut ThreadDelay)?;
    Ok(())
}
