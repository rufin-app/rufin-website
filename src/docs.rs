//! Markdown docs from the `docs/` folder, served under `/docs`.
//!
//! Every `.md` file becomes a page, and every subfolder becomes its own
//! endpoint, whose page is the `about.md` inside it:
//!
//! - `docs/about.md`       -> `/docs`
//! - `docs/install.md`     -> `/docs/install`
//! - `docs/thing/about.md` -> `/docs/thing`
//! - `docs/thing/setup.md` -> `/docs/thing/setup`
//!
//! A leading number sets the order in the sidebar and stays out of the URL and title:
//! `docs/20-library/10-search.md` -> `/docs/library/search`. Names sort as text, so give
//! siblings numbers of the same width. Unnumbered names follow, alphabetically.
//!
//! A folder without an `about.md` still gets a page that lists what is inside it.
//! Other files (images, ...) are served as they are: `docs/thing/shot.png` -> `/docs/thing/shot.png`.

use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};

use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, TagEnd, html};

pub const DIR: &str = "docs";
const ROOT: &str = "/docs";
const ABOUT: &str = "about";

struct Folder {
    route: String,
    title: String,
    about: Option<PathBuf>,
    /// The `.md` files in this folder, except `about.md`, and its subfolders, in sidebar order
    children: Vec<Node>,
}

enum Node {
    Page(Page),
    Folder(Folder),
}

struct Page {
    route: String,
    title: String,
    path: PathBuf,
}

/// What a docs URL shows
enum Content<'a> {
    Markdown(&'a Path),
    /// A folder with no `about.md`: list its contents
    Listing(&'a Folder),
}

/// Reads the whole `docs/` tree. A missing folder just means there are no docs yet.
fn scan_root() -> io::Result<Folder> {
    let dir = Path::new(DIR);
    if !dir.is_dir() {
        return Ok(Folder {
            route: ROOT.into(),
            title: "Docs".into(),
            about: None,
            children: Vec::new(),
        });
    }
    scan(dir, ROOT.into(), "Docs")
}

fn scan(dir: &Path, route: String, name: &str) -> io::Result<Folder> {
    let mut entries = fs::read_dir(dir)?.collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(|e| e.file_name());

    let subdirs: Vec<String> = entries
        .iter()
        .filter(|e| e.path().is_dir())
        .map(|e| unnumbered(&e.file_name().to_string_lossy()).to_owned())
        .collect();

    let mut folder = Folder {
        route,
        title: String::new(),
        about: None,
        children: Vec::new(),
    };

    for entry in entries {
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            let name = unnumbered(&file_name);
            let route = format!("{}/{name}", folder.route);
            folder
                .children
                .push(Node::Folder(scan(&path, route, name)?));
        } else if let Some(stem) = file_name.strip_suffix(".md") {
            let stem = unnumbered(stem);
            if stem == ABOUT {
                folder.about = Some(path);
            } else if subdirs.iter().any(|d| d == stem) {
                eprintln!(
                    "warning: {} is ignored, the folder {stem}/ already uses its URL",
                    path.display()
                );
            } else {
                folder.children.push(Node::Page(Page {
                    route: format!("{}/{stem}", folder.route),
                    title: title_of(&path, stem),
                    path,
                }));
            }
        }
    }

    folder.title = match &folder.about {
        Some(about) => title_of(about, name),
        None => prettify(name),
    };
    Ok(folder)
}

/// `20-library` -> `library`: the name without its ordering number
fn unnumbered(name: &str) -> &str {
    match name.split_once('-') {
        Some((number, rest))
            if !number.is_empty()
                && !rest.is_empty()
                && number.bytes().all(|b| b.is_ascii_digit()) =>
        {
            rest
        }
        _ => name,
    }
}

/// The page title: the first `# Heading` in the file, or else the file name
fn title_of(path: &Path, fallback: &str) -> String {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| {
            text.lines()
                .find_map(|line| line.strip_prefix("# ").map(|t| t.trim().to_string()))
        })
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| prettify(fallback))
}

/// `getting-started` -> `Getting started`
fn prettify(name: &str) -> String {
    let name = name.replace(['-', '_'], " ");
    let mut chars = name.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => name,
    }
}

fn find<'a>(folder: &'a Folder, route: &str) -> Option<(&'a str, Content<'a>)> {
    if folder.route == route {
        let content = match &folder.about {
            Some(about) => Content::Markdown(about),
            None => Content::Listing(folder),
        };
        return Some((&folder.title, content));
    }
    folder.children.iter().find_map(|child| match child {
        Node::Page(page) if page.route == route => {
            Some((page.title.as_str(), Content::Markdown(&page.path)))
        }
        Node::Page(_) => None,
        Node::Folder(sub) => find(sub, route),
    })
}

fn all_routes(folder: &Folder, out: &mut Vec<String>) {
    out.push(folder.route.clone());
    for child in &folder.children {
        match child {
            Node::Page(page) => out.push(page.route.clone()),
            Node::Folder(sub) => all_routes(sub, out),
        }
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn link(route: &str, title: &str, current: &str) -> String {
    let active = if route == current {
        r#" aria-current="page""#
    } else {
        ""
    };
    format!(
        r#"<a href="{}"{active}>{}</a>"#,
        escape(route),
        escape(title)
    )
}

/// The navigation tree shown next to every docs page
fn sidebar(folder: &Folder, current: &str) -> String {
    let mut out = format!("<li>{}", link(&folder.route, &folder.title, current));
    if !folder.children.is_empty() {
        out.push_str("<ul>");
        for child in &folder.children {
            match child {
                Node::Page(page) => {
                    out += &format!("<li>{}</li>", link(&page.route, &page.title, current));
                }
                Node::Folder(sub) => out += &sidebar(sub, current),
            }
        }
        out.push_str("</ul>");
    }
    out.push_str("</li>");
    out
}

fn markdown(text: &str) -> String {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_HEADING_ATTRIBUTES;
    let mut events = Parser::new_ext(text, options).collect::<Vec<_>>();
    // Every heading gets an id from its words, so a page can link to its sections.
    for start in 0..events.len() {
        let Event::Start(Tag::Heading { id: None, .. }) = &events[start] else {
            continue;
        };
        let words = events[start + 1..]
            .iter()
            .take_while(|event| !matches!(event, Event::End(TagEnd::Heading(_))))
            .filter_map(|event| match event {
                Event::Text(text) | Event::Code(text) => Some(text.as_ref()),
                _ => None,
            })
            .collect::<String>();
        if let Event::Start(Tag::Heading { id, .. }) = &mut events[start] {
            *id = Some(CowStr::from(slug(&words)));
        }
    }
    let mut out = String::new();
    html::push_html(&mut out, events.into_iter());
    out
}

/// A heading's words as a link target: lower case, spaces as dashes, other punctuation left out.
fn slug(words: &str) -> String {
    words
        .to_lowercase()
        .split_whitespace()
        .map(|word| {
            word.chars()
                .filter(|c| c.is_alphanumeric() || *c == '-')
                .collect::<String>()
        })
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn listing(folder: &Folder) -> String {
    let mut out = format!(
        r#"<h1>{}</h1><ul class="docs-listing">"#,
        escape(&folder.title)
    );
    for child in &folder.children {
        let (route, title) = match child {
            Node::Page(page) => (&page.route, &page.title),
            Node::Folder(sub) => (&sub.route, &sub.title),
        };
        out += &format!("<li>{}</li>", link(route, title, ""));
    }
    out.push_str("</ul>");
    out
}

fn render_in(root: &Folder, route: &str) -> io::Result<Option<String>> {
    let Some((title, content)) = find(root, route) else {
        return Ok(None);
    };
    let body = match content {
        Content::Markdown(path) => markdown(&fs::read_to_string(path)?),
        Content::Listing(folder) => listing(folder),
    };
    let html = crate::page(include_str!("../templates/docs.html"))
        .replace("{{ title }}", &escape(title))
        .replace("{{ sidebar }}", &sidebar(root, route))
        .replace("{{ content }}", &body);
    Ok(Some(html))
}

/// Renders the docs page at `route` (e.g. `/docs/thing`), or `None` if there is none.
/// Reads the files on every call, so edits show up without restarting the server.
pub fn render(route: &str) -> io::Result<Option<String>> {
    let route = route.trim_end_matches('/');
    render_in(&scan_root()?, route)
}

/// Every docs page as (route, HTML), for the static build
pub fn render_all() -> io::Result<Vec<(String, String)>> {
    let root = scan_root()?;
    let mut routes = Vec::new();
    all_routes(&root, &mut routes);
    routes
        .into_iter()
        .map(|route| {
            let html = render_in(&root, &route)?.expect("route came from the docs tree");
            Ok((route, html))
        })
        .collect()
}

/// The non-markdown file a docs URL points to (`/docs/a/b.png` -> `docs/a/b.png`), if any
pub fn asset(route: &str) -> Option<PathBuf> {
    let rest = route.strip_prefix(ROOT)?.strip_prefix('/')?;
    let rest = Path::new(rest);
    // Only plain names, so a URL can never reach outside docs/
    if !rest.components().all(|c| matches!(c, Component::Normal(_))) {
        return None;
    }
    // Folders are found by their name without the ordering number, as their routes are
    let mut path = PathBuf::from(DIR);
    let mut parts = rest.components().peekable();
    while let Some(part) = parts.next() {
        let name = part.as_os_str();
        if parts.peek().is_none() {
            path.push(name);
            break;
        }
        let name = name.to_str()?;
        path = fs::read_dir(&path)
            .ok()?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .find(|dir| {
                dir.is_dir()
                    && dir
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| unnumbered(n) == name)
            })?;
    }
    (path.is_file() && path.extension().is_none_or(|ext| ext != "md")).then_some(path)
}

/// Copies the non-markdown files from `docs/` into `out_dir`, keeping the folder layout
pub fn copy_assets(out_dir: &Path) -> io::Result<()> {
    fn copy(from: &Path, to: &Path) -> io::Result<()> {
        for entry in fs::read_dir(from)? {
            let path = entry?.path();
            let name = path.file_name().unwrap();
            if path.is_dir() {
                copy(&path, &to.join(unnumbered(&name.to_string_lossy())))?;
            } else if path.extension().is_none_or(|ext| ext != "md") {
                fs::create_dir_all(to)?;
                fs::copy(&path, to.join(name))?;
            }
        }
        Ok(())
    }
    let dir = Path::new(DIR);
    if dir.is_dir() {
        copy(dir, out_dir)
    } else {
        Ok(())
    }
}
