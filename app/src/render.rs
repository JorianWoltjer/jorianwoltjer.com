use std::sync::LazyLock;

use dom_query::Document;
use fancy_regex::Regex;
use markdown::message::Message;
use syntect::{
    html::{ClassStyle, ClassedHTMLGenerator},
    parsing::{SyntaxSet, SyntaxSetBuilder},
    util::LinesWithEndings,
};

static SLUG_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(&.*?;|[^\w])+").unwrap());
static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(|| {
    let mut syntax_builder = SyntaxSetBuilder::new();
    syntax_builder.add_from_folder("syntaxes", true).unwrap();
    syntax_builder.add_plain_text_syntax();
    syntax_builder.build()
});

fn capitalize(value: &str) -> String {
    let mut chars = value.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

fn slugify(title: &str) -> String {
    SLUG_REGEX
        .replace_all(title, "-")
        .trim_matches('-')
        .to_string()
        .to_lowercase()
}

pub fn markdown_to_html(markdown: &str) -> Result<String, Message> {
    let markdown = markdown.replace("\r\n", "\n");
    let html = markdown::to_html_with_options(
        &markdown,
        &markdown::Options {
            parse: markdown::ParseOptions::gfm(),
            compile: markdown::CompileOptions {
                allow_dangerous_html: true, // Don't care about Self-XSS, required for <iframe>
                ..markdown::CompileOptions::default()
            },
        },
    )?;
    let document = Document::fragment(html);

    // Add IDs and links to headings
    for heading in &document.select("h1, h2, h3, h4, h5, h6") {
        if !heading.has_attr("id") {
            heading.set_attr("id", &slugify(&heading.text()));
        }
    }
    for heading in &document.select("h2, h3, h4, h5, h6") {
        let Some(id) = heading.id() else {
            continue;
        };

        let heading = *heading.nodes().first().unwrap();
        let link = document.tree.new_element("a");
        link.set_attr("href", &format!("#{id}"));
        for child in heading.children() {
            link.append_child(&child);
        }
        heading.append_child(&link);
    }

    // Syntax highlighting in code blocks
    for code in &document.select("pre > code") {
        let Some(language) = code.class().and_then(|class| {
            class
                .split_ascii_whitespace()
                .find_map(|class| class.strip_prefix("language-"))
                .map(str::to_owned)
        }) else {
            continue;
        };
        let (language, wrap) = language
            .strip_suffix("+wrap")
            .map_or((language.as_str(), false), |language| (language, true));

        let syntax_token = match language.to_ascii_lowercase().as_str() {
            "regex" => "re",
            "arduino" => "cpp",
            "nunjucks" => "jinja2",
            "apache" => "Apache Conf",
            "assembly" => "asm",
            _ => language,
        };
        let syntax = SYNTAXES.find_syntax_by_token(syntax_token);
        let display_language = match language.to_ascii_lowercase().as_str() {
            "bash" | "sh" => "Bash".to_owned(),
            "http" => "HTTP".to_owned(),
            "conf" => "Configuration".to_owned(),
            "svg" => "SVG".to_owned(),
            "log" => "Log".to_owned(),
            "arduino" => "Arduino".to_owned(),
            _ => syntax.map_or_else(|| capitalize(language), |syntax| syntax.name.clone()),
        };
        let syntax = syntax.unwrap_or_else(|| SYNTAXES.find_syntax_plain_text());
        let mut html_generator = ClassedHTMLGenerator::new_with_class_style(
            syntax,
            &SYNTAXES,
            ClassStyle::SpacedPrefixed { prefix: "hl-" },
        );
        for line in LinesWithEndings::from(&code.text()) {
            html_generator
                .parse_html_for_line_which_includes_newline(line)
                .unwrap();
        }

        code.set_html(html_generator.finalize());
        code.remove_attr("class");
        code.set_attr("data-lang", &display_language);
        if wrap {
            code.add_class("wrap");
        }
    }

    // Figures (images and videos)
    for image in &document.select("img[src]") {
        if image.ancestors(None).is("figure") {
            continue;
        }

        let paragraph = image.ancestors(None).filter("p").first();
        let is_standalone = paragraph.exists()
            && paragraph.text().trim().is_empty()
            && paragraph.children().length() == 1
            && paragraph.select("img").length() == 1;

        let src = image.attr("src").unwrap();
        let alt = image.attr_or("alt", "");
        let media = if src.ends_with(".mp4") {
            let video = document.tree.new_element("video");
            video.set_attr("controls", "");
            video.set_attr("src", &format!("/img/blog/{src}"));
            let image = *image.nodes().first().unwrap();
            image.insert_before(&video);
            image.remove_from_parent();
            video
        } else if src.contains(':') || src.starts_with('/') {
            *image.nodes().first().unwrap()
        } else {
            let srcset = [640, 1280, 1920]
                .map(|width| {
                    format!(
                        "/cdn-cgi/image/format=auto,fit=scale-down,width={width}/img/blog/{src} {width}w"
                    )
                })
                .join(", ");
            image.set_attr("srcset", &srcset);
            image.set_attr("sizes", "50vw");
            image.set_attr("src", &format!("/cdn-cgi/image/format=auto/img/blog/{src}"));
            *image.nodes().first().unwrap()
        };

        let figure = document.tree.new_element("figure");
        if is_standalone {
            let paragraph = *paragraph.nodes().first().unwrap();
            paragraph.insert_before(&figure);
            for child in paragraph.children() {
                figure.append_child(&child);
            }
            paragraph.remove_from_parent();
        } else {
            media.insert_before(&figure);
            figure.append_child(&media);
        }

        let caption = document.tree.new_element("figcaption");
        caption.append_child(&document.tree.new_text(alt));
        figure.append_child(&caption);
    }

    // Code block headers
    for block in &document.select("pre") {
        let code = block.select_single("code");
        if code.is_empty() {
            continue;
        }

        let block = *block.nodes().first().unwrap();
        let wrapper = document.tree.new_element("div");
        wrapper.set_attr("class", "code-block");
        block.insert_before(&wrapper);

        let header = document.tree.new_element("div");
        header.set_attr("class", "code-block-header");
        let language = document.tree.new_element("span");
        language.append_child(&document.tree.new_text(code.attr_or("data-lang", "")));
        header.append_child(&language);
        let copy = document.tree.new_element("i");
        copy.set_attr("class", "fa-solid fa-copy copy");
        header.append_child(&copy);

        wrapper.append_child(&header);
        wrapper.append_child(&block);
    }

    // Open non-fragment links in a new tab
    for anchor in &document.select("a[href]") {
        if !anchor.attr("href").unwrap().starts_with('#') {
            anchor.set_attr("target", "_blank");
        }
    }

    Ok(document.inner_html().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(markdown: &str) -> Document {
        Document::fragment(markdown_to_html(markdown).unwrap())
    }

    #[test]
    fn adds_heading_ids_and_links() {
        let document = render("## Hello *world*");
        let heading = document.select_single("h2");
        let link = heading.select_single("a");

        assert_eq!(heading.id().as_deref(), Some("hello-world"));
        assert_eq!(link.attr("href").as_deref(), Some("#hello-world"));
        assert_eq!(link.inner_html().as_ref(), "Hello <em>world</em>");
    }

    #[test]
    fn highlights_and_wraps_code_blocks() {
        let document = render("```rust+wrap\nfn main() {}\n```");
        let block = document.select_single(".code-block");
        let code = block.select_single("pre > code");

        assert_eq!(
            block
                .select_single(".code-block-header span")
                .text()
                .as_ref(),
            "Rust"
        );
        assert_eq!(code.attr("data-lang").as_deref(), Some("Rust"));
        assert!(code.has_class("wrap"));
        assert_eq!(code.text().as_ref(), "fn main() {}\n");
    }

    #[test]
    fn displays_readable_code_block_languages() {
        for (language, expected) in [
            ("js", "JavaScript"),
            ("py", "Python"),
            ("bash", "Bash"),
            ("sh", "Bash"),
            ("http", "HTTP"),
            ("conf", "Configuration"),
            ("SVG", "SVG"),
            ("Log", "Log"),
            ("RegEx", "Regular Expression"),
            ("Arduino", "Arduino"),
            ("Nunjucks", "Jinja2"),
            ("Apache", "Apache Conf"),
            ("Assembly", "Assembly (x86_64)"),
            ("tree", "Tree"),
            ("payload", "Payload"),
        ] {
            let document = render(&format!("```{language}\ntest\n```"));
            let block = document.select_single(".code-block");

            assert_eq!(
                block
                    .select_single(".code-block-header span")
                    .text()
                    .as_ref(),
                expected
            );
            assert_eq!(
                block.select_single("code").attr("data-lang").as_deref(),
                Some(expected)
            );
        }
    }

    #[test]
    fn highlights_directory_trees() {
        let document = render(
            "```tree\nroot/\n├── src/\n├── Dockerfile\n│   ...\n└── main.rs  <-- important\n```",
        );
        let code = document.select_single("code");

        assert!(code.select_single(".hl-comment").exists());
        assert!(code.select_single(".hl-comment.hl-ellipsis").exists());
        assert!(code.select_single(".hl-entity.hl-name.hl-section").exists());
        assert!(code.select_single(".hl-string.hl-filename").exists());
        assert!(code
            .select_single(".hl-support.hl-function.hl-file-extension")
            .exists());
        assert!(code.select_single(".hl-comment.hl-annotation").exists());
    }

    #[test]
    fn wraps_unlabelled_code_blocks() {
        let document = render("```\nplain text\n```");
        let block = document.select_single(".code-block");

        assert!(block.exists());
        assert_eq!(
            block
                .select_single(".code-block-header span")
                .text()
                .as_ref(),
            ""
        );
        assert_eq!(block.select_single("code").text().as_ref(), "plain text\n");
    }

    #[test]
    fn renders_images_as_figures() {
        let document = render("![A & B](image.png)");
        let figure = document.select_single("figure");
        let image = figure.select_single("img");

        assert!(!figure.parent().is("p"));
        assert_eq!(figure.select_single("figcaption").text().as_ref(), "A & B");
        assert_eq!(
            image.attr("src").as_deref(),
            Some("/cdn-cgi/image/format=auto/img/blog/image.png")
        );
        assert!(image.attr("srcset").unwrap().contains("image.png 1920w"));
    }

    #[test]
    fn only_opens_non_fragment_links_in_new_tabs() {
        let document = render("[section](#section) [page](/about)");

        assert!(!document
            .select_single(r##"a[href="#section"]"##)
            .has_attr("target"));
        assert_eq!(
            document
                .select_single(r#"a[href="/about"]"#)
                .attr("target")
                .as_deref(),
            Some("_blank")
        );
    }
}
