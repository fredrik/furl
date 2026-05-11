use anyhow::Result;
use clap::Parser;
use std::io::{self, Write};

#[derive(Parser)]
#[command(name = "furl", about = "a tiny curl clone")]
struct Args {
    url: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let resp = reqwest::blocking::get(&args.url)?;
    let mut out = io::stdout().lock();
    out.write_all(&resp.bytes()?)?;
    Ok(())
}
