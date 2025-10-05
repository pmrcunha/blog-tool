use clap::{Parser, ValueEnum};
use clio::Input;
use std::fmt;

fn generate_html(markdown_src: &String) -> Result<String, markdown::message::Message> {
    let html = markdown::to_html_with_options(markdown_src, &markdown::Options::gfm())?;
    Ok(html)
}

#[derive(Clone, Debug, ValueEnum)]
enum OutputFormat {
    Html,
    Nostr,
}

impl fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            OutputFormat::Html => write!(f, "html"),
            OutputFormat::Nostr => write!(f, "nostr"),
        }
    }
}

/// Takes a blog post written in markdown and generates HTML or Nostr versions of the post
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
#[clap(name = "blog")]
struct Args {
    /// Input file, use '-' for stdin
    #[clap(value_parser, default_value = "-")]
    input: Input,

    /// Output format
    #[arg(short, long, default_value_t = OutputFormat::Html)]
    format: OutputFormat,
}

fn main() -> clio::Result<()> {
    let mut args = Args::parse();

    let src = std::io::read_to_string(&mut args.input)?;

    std::io::copy(&mut args.input, &mut std::io::stdout())?;

    let html = generate_html(&src);

    println!("{}", &html.expect("oops"));

    Ok(())
}
