use askama::Template;
use pulldown_cmark::{Options, Parser, html};
use std::collections::HashSet;
use std::env;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Page {
    title: String,
    description: String,
    slug: String,
    body: String,
    kind: String,
    date: String,
    tags: Vec<String>,
}

#[derive(Template)]
#[template(path = "page.html")]
struct PageTemplate<'a> {
    site_name: &'a str,
    site_role: &'a str,
    page: &'a Page,
    base_url: &'a str,
    projects: &'a [Page],
}

fn main() -> Result<()> {
    match env::args().nth(1).as_deref() {
        Some("build") => build(Path::new("."), Path::new("dist")),
        Some(command) => Err(format!("unknown command: {command}. Try `build`.").into()),
        None => Err("missing command. Try `cargo run --release -- build`.".into()),
    }
}

fn build(root: &Path, output: &Path) -> Result<()> {
    let pages: Vec<Page> = load_pages(&root.join("content"))?
        .into_iter()
        .filter(|page| page.kind != "draft" && page.kind != "private")
        .collect();
    let mut projects: Vec<Page> = pages
        .iter()
        .filter(|page| page.kind == "project")
        .cloned()
        .collect();
    projects.sort_by(|left, right| right.date.cmp(&left.date));
    let base_url = env::var("SITE_BASE_URL").unwrap_or_default();
    let site_name = env::var("SITE_NAME").unwrap_or_else(|_| "Kyle Fairbairn".to_owned());
    let site_role =
        env::var("SITE_ROLE").unwrap_or_else(|_| "Engineer and problem solver".to_owned());
    if output.exists() {
        fs::remove_dir_all(output)?;
    }
    fs::create_dir_all(output)?;
    copy_directory(&root.join("static"), output)?;
    for page in &pages {
        let destination = if page.slug == "index" {
            output.join("index.html")
        } else {
            output.join(&page.slug).join("index.html")
        };
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        let rendered = PageTemplate {
            site_name: &site_name,
            site_role: &site_role,
            page,
            base_url: &base_url,
            projects: &projects,
        }
        .render()?;
        fs::write(destination, rendered)?;
    }
    Ok(())
}

fn load_pages(content_dir: &Path) -> Result<Vec<Page>> {
    let mut paths = Vec::new();
    collect_markdown(content_dir, &mut paths)?;
    let mut slugs = HashSet::new();
    let mut pages = Vec::new();
    for path in paths {
        let page = parse_page(&fs::read_to_string(&path)?, &path)?;
        if !slugs.insert(page.slug.clone()) {
            return Err(format!("duplicate output path: {}", page.slug).into());
        }
        pages.push(page);
    }
    pages.sort_by_key(|page| page.slug.clone());
    if !slugs.contains("index") {
        return Err("content is missing the required index page".into());
    }
    Ok(pages)
}

fn collect_markdown(directory: &Path, paths: &mut Vec<PathBuf>) -> Result<()> {
    if !directory.exists() {
        return Err(format!("missing content directory: {}", directory.display()).into());
    }
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_markdown(&path, paths)?;
        } else if path.extension().is_some_and(|extension| extension == "md") {
            paths.push(path);
        }
    }
    Ok(())
}

fn parse_page(source: &str, path: &Path) -> Result<Page> {
    let (metadata, markdown) = source
        .split_once("\n---\n")
        .ok_or_else(|| format!("{} is missing metadata separator", path.display()))?;
    let mut title = None;
    let mut description = None;
    let mut slug = None;
    let mut kind = None;
    let mut date = String::new();
    let mut tags = Vec::new();
    for line in metadata.lines() {
        let (key, value) = line
            .split_once(':')
            .ok_or_else(|| format!("invalid metadata in {}", path.display()))?;
        let value = value.trim().trim_matches('"');
        match key.trim() {
            "title" => title = Some(value.to_owned()),
            "description" => description = Some(value.to_owned()),
            "slug" => slug = Some(value.to_owned()),
            "kind" => kind = Some(value.to_owned()),
            "date" => date = value.to_owned(),
            "tags" => {
                tags = value
                    .split(',')
                    .map(str::trim)
                    .filter(|tag| !tag.is_empty())
                    .map(str::to_owned)
                    .collect()
            }
            _ => {}
        }
    }
    let required = |value: Option<String>, name: &str| -> Result<String> {
        value.ok_or_else(|| {
            format!("{} is missing required metadata: {name}", path.display()).into()
        })
    };
    Ok(Page {
        title: required(title, "title")?,
        description: required(description, "description")?,
        slug: required(slug, "slug")?,
        kind: required(kind, "kind")?,
        date,
        tags,
        body: markdown_to_html(markdown.trim()),
    })
}

fn markdown_to_html(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);
    let mut output = String::new();
    html::push_html(&mut output, Parser::new_ext(markdown, options));
    output
}

fn copy_directory(source: &Path, destination: &Path) -> Result<()> {
    if !source.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(source)? {
        let path = entry?.path();
        let target = destination.join(path.file_name().ok_or("invalid static asset name")?);
        if path.is_dir() {
            fs::create_dir_all(&target)?;
            copy_directory(&path, &target)?;
        } else {
            fs::copy(path, target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn renders_markdown_and_metadata() {
        let page = parse_page("title: Test\ndescription: A test\nslug: test\nkind: project\ntags: Rust, HTML\n---\n\n# Hello\n\nA **bold** idea.", Path::new("test.md")).unwrap();
        assert_eq!(page.title, "Test");
        assert!(page.body.contains("<h1>Hello</h1>"));
        assert!(page.body.contains("<strong>bold</strong>"));
        assert_eq!(page.tags, vec!["Rust", "HTML"]);
    }

    #[test]
    fn loads_pages_and_keeps_draft_kind_explicit() {
        let dir = tempdir().unwrap();
        fs::write(
            dir.path().join("index.md"),
            "title: Home\ndescription: Home\nslug: index\nkind: page\n---\nPublic",
        )
        .unwrap();
        fs::write(
            dir.path().join("draft.md"),
            "title: Draft\ndescription: Draft\nslug: draft\nkind: draft\n---\nPrivate",
        )
        .unwrap();
        let pages = load_pages(dir.path()).unwrap();
        assert_eq!(pages.len(), 2);
        assert!(pages.iter().any(|page| page.kind == "draft"));
    }

    #[test]
    fn rejects_duplicate_slugs() {
        let dir = tempdir().unwrap();
        for name in ["one.md", "two.md"] {
            fs::write(
                dir.path().join(name),
                format!("title: {name}\ndescription: Test\nslug: same\nkind: page\n---\nText"),
            )
            .unwrap();
        }
        assert!(
            load_pages(dir.path())
                .unwrap_err()
                .to_string()
                .contains("duplicate output path")
        );
    }
}
