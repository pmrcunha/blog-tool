use clap::Parser;

fn get_sample() -> String {
    let md = "
---
tags:
  - philosophy
status: Draft
---

Science is finite, at least for the observed universe.

If we understand all matter, how to set it in a specific state, etc., We can produce any matter, we can live forever, we can travel at the speed of light (by transmitting a data description of our state as matter, instead of the matter itself).

When everything is understood and explainable, what will we occupy ourselves with?

Despite our understanding of everything, we will still be sentient beings - we'll still have wills and intents. 

There are many more ways to combine matter than there are phenomena to understand in matter. Creativity will exist long after we have understanding of everything. But there will never be a reason to explore all possible States of the system, specially  cause some states are undesirable.

Basically, creativity will be used to satisfy our wills and intents. We will know why we want it, but I dont believe that understanding will stop us from experiencing our reality. 

We can do that today with art. Suspend our need to explain it, as if we already had knowledge of everything. Simply appreciate how a certain combination of materials has the capacity to make us feel curious, angry, joyful, fearful, etc..
";
    md.into()
}

fn generate_html(markdown_src: &String) -> Result<String, markdown::message::Message> {
    let html = markdown::to_html_with_options(markdown_src, &markdown::Options::gfm())?;
    Ok(html)
}

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of the person to greet
    #[arg(short, long)]
    name: String,

    /// Number of times to greet
    #[arg(short, long, default_value_t = 1)]
    count: u8,
}

fn main() -> Result<(), markdown::message::Message> {
    let args = Args::parse();

    for _ in 0..args.count {
        println!("Hello {}!", args.name);
    }

    let md_src = get_sample();
    let html = generate_html(&md_src);

    println!("{}", &html.expect("oops"));

    println!(
        "{}",
        markdown::to_html_with_options(
            "* [x] contact ~Mercury~Venus at hi@venus.com!",
            &markdown::Options::gfm()
        )?
    );
    Ok(())
}
