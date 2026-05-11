use anyhow::Result;
use clap::Parser;
use reqwest::blocking::Client;
use reqwest::Method;
use std::io::{self, Write};

#[derive(Parser, Debug)]
#[command(name = "furl", about = "a tiny curl clone")]
struct Args {
    url: String,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::limited(8))
        .build()?;

    let method = Method::GET;

    let req = client.request(method, &args.url);

    let resp = req.send()?;

    let mut out = io::stdout().lock();

    out.write_all(&resp.bytes()?)?;
    Ok(())
}
