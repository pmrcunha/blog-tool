mod html;
mod nostr;

use clap::{Parser, ValueEnum};
use clio::Input;
use html::generate_html;
use nostr::generate_nostr;
use std::fmt;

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
    #[clap(value_parser)]
    input: Input,

    /// Output format
    #[arg(short, long, default_value_t = OutputFormat::Html)]
    format: OutputFormat,

    /// HTML template file with article slot
    #[arg(short, long)]
    template: Option<String>,

    /// Nostr public key (npub) for event generation
    #[arg(short, long)]
    npub: Option<String>,
}

fn main() {
    let mut args = Args::parse();

    let input = std::io::read_to_string(&mut args.input).expect("Failed to read input file");
    let output = match args.format {
        OutputFormat::Html => generate_html(&input, args.template.as_deref())
            .unwrap_or_else(|e| panic!("Error generating HTML: {}", e)),
        OutputFormat::Nostr => {
            let npub = args.npub.as_deref().unwrap_or("");
            generate_nostr(&input, &npub.to_string())
                .unwrap_or_else(|e| panic!("Error generating Nostr event: {}", e))
        }
    };

    println!("{}", &output);
}
