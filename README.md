# Blog Tool

![Weekend Project](https://img.shields.io/badge/kind-weekend_project-blue) ![WIP](https://img.shields.io/badge/status-in_progress-yellow)

## Features

- Convert a markdown file into an HTML page for a blog post or a nostr long form article event
- Provide an HTML template to inject the blog post in
- Generate an index page from a folder of markdown blog posts
- Read date and tags from frontmatter

## API

`blog --format [FORMAT] [INPUT]`

### Options
- *format* - [html, nostr] Generates an HTML string or a nostr event in JSON
- *template* - path to an HTML file to use as a template in the HTML generation

### Arguments
- *input* - path to the markdown file for this blog


