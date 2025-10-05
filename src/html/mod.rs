use markdown::{Constructs, Options, ParseOptions, to_html_with_options};
use std::fs;

pub fn generate_html(markdown_src: &str, template_path: Option<&str>) -> Result<String, String> {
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

    match template_path {
        Some(path) => {
            let template =
                fs::read_to_string(path).map_err(|_| "Failed to read template file".to_string())?;
            Ok(template.replace(r#"<slot name="article" />"#, &html))
        }
        None => Ok(html),
    }
}
