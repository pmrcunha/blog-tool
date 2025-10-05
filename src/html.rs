use markdown::{Constructs, Options, ParseOptions, to_html_with_options};

pub fn generate_html(markdown_src: &String) -> Result<String, &str> {
    let html = to_html_with_options(
        markdown_src,
        &Options {
            parse: markdown::ParseOptions {
                constructs: Constructs {
                    frontmatter: true,
                    ..Constructs::gfm()
                },
                ..ParseOptions::gfm()
            },
            ..Options::gfm()
        },
    )
    .expect("Markdown parsing error");
    Ok(html)
}
