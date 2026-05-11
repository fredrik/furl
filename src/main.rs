use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
#[command(name = "furl", about = "a tiny curl clone")]
struct Args {
    url: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let mut resp = reqwest::blocking::get(&args.url)?;
    let mut out = std::io::stdout().lock();
    resp.copy_to(&mut out)?;
    Ok(())
}
