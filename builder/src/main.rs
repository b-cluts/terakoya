//! The terakoya's site builder.
//!
//! Reads `pages/` (markdown with a TOML front matter), `credits.toml` and
//! `assets/`, and writes a static site to `dist/`. No network, no runtime
//! dependencies: the output is plain files any web server can hand out.
//!
//! Beyond plain markdown, a page may use fenced blocks:
//!
//! ```text
//! ::: figure core-plane
//! Caption, in markdown.
//! :::
//!
//! ::: tehon        (also: copy, vary, master)
//! Markdown, and devices such as <tera-soroban bits="1"></tera-soroban>.
//! :::
//! ```
//!
//! The build fails if a figure has no entry in `credits.toml`, or if an image
//! sits in `assets/img/` without one. A photo without a credit never ships.

use pulldown_cmark::{html, Options, Parser};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

type Res<T> = Result<T, String>;

#[derive(Deserialize)]
struct Credit {
    file: String,
    title: String,
    author: String,
    license: String,
    license_url: String,
    source: String,
    alt: String,
    changes: Option<String>,
    /// What to call it in the credit line. Defaults to "Photo".
    kind: Option<String>,
}

#[derive(Deserialize)]
struct SubjectsFile {
    subject: Vec<Subject>,
}

#[derive(Deserialize)]
struct Subject {
    dir: String,
    kanji: String,
    name: String,
    title: String,
    summary: String,
}

#[derive(Deserialize)]
struct Front {
    title: String,
    summary: String,
}

struct Page {
    subject: usize,
    /// Path below `dist/`, e.g. `beads/the-bit.html`.
    href: String,
    front: Front,
    body: String,
}

fn main() -> ExitCode {
    let root = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    match build(&root) {
        Ok(n) => {
            println!("built {n} page(s) into {}", root.join("dist").display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("build failed: {e}");
            ExitCode::FAILURE
        }
    }
}

fn build(root: &Path) -> Res<usize> {
    let credits: BTreeMap<String, Credit> = read_toml(&root.join("credits.toml"))?;
    check_credits(root, &credits)?;
    let subjects: SubjectsFile = read_toml(&root.join("pages/subjects.toml"))?;
    let subjects = subjects.subject;

    let mut pages = Vec::new();
    for (i, subject) in subjects.iter().enumerate() {
        let dir = root.join("pages").join(&subject.dir);
        let mut files: Vec<PathBuf> = match fs::read_dir(&dir) {
            Ok(rd) => rd
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|x| x == "md"))
                .collect(),
            // A subject may be announced before any of its pages are written.
            Err(_) => Vec::new(),
        };
        files.sort();
        for file in files {
            let src = read(&file)?;
            let (front, body_src) = split_front(&src).map_err(|e| at(&file, e))?;
            let front: Front = toml::from_str(front).map_err(|e| at(&file, e))?;
            let body = render_body(body_src, &credits, "../").map_err(|e| at(&file, e))?;
            let stem = file.file_stem().unwrap().to_string_lossy();
            let href = format!("{}/{}.html", strip_order(&subject.dir), strip_order(&stem));
            pages.push(Page { subject: i, href, front, body });
        }
    }

    let dist = root.join("dist");
    if dist.exists() {
        fs::remove_dir_all(&dist).map_err(|e| at(&dist, e))?;
    }
    copy_dir(&root.join("assets"), &dist.join("assets"))?;

    for (i, page) in pages.iter().enumerate() {
        let subject = &subjects[page.subject];
        let prev = i.checked_sub(1).map(|j| &pages[j]);
        let next = pages.get(i + 1);
        let html = page_html(page, subject, prev, next);
        write(&dist.join(&page.href), &html)?;
    }
    write(&dist.join("index.html"), &index_html(&subjects, &pages))?;
    write(&dist.join("credits.html"), &credits_html(&credits))?;
    Ok(pages.len())
}

// ---------------------------------------------------------------- credits

/// Every credited file must exist, and every image must be credited.
fn check_credits(root: &Path, credits: &BTreeMap<String, Credit>) -> Res<()> {
    let img = root.join("assets/img");
    for (id, c) in credits {
        if !img.join(&c.file).is_file() {
            return Err(format!("credits.toml: [{id}] names {}, which is not in assets/img/", c.file));
        }
    }
    for entry in fs::read_dir(&img).map_err(|e| at(&img, e))? {
        let name = entry.map_err(|e| at(&img, e))?.file_name().to_string_lossy().into_owned();
        if !credits.values().any(|c| c.file == name) {
            return Err(format!("assets/img/{name} has no entry in credits.toml; uncredited images do not ship"));
        }
    }
    Ok(())
}

fn credit_line(c: &Credit) -> String {
    let changes = c.changes.as_deref().map(|s| format!(" {}", esc(s))).unwrap_or_default();
    format!(
        "<a href=\"{}\">{}</a> by {}, <a href=\"{}\">{}</a>.{}",
        esc(&c.source), esc(&c.title), esc(&c.author), esc(&c.license_url), esc(&c.license), changes
    )
}

// ---------------------------------------------------------------- markdown

fn md(src: &str) -> String {
    let opts = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_SMART_PUNCTUATION;
    let mut out = String::new();
    html::push_html(&mut out, Parser::new_ext(src, opts));
    out
}

fn split_front(src: &str) -> Res<(&str, &str)> {
    let rest = src.strip_prefix("+++\n").ok_or("page must begin with a +++ front matter block")?;
    let end = rest.find("\n+++\n").ok_or("front matter is never closed with +++")?;
    Ok((&rest[..end + 1], &rest[end + 5..]))
}

/// Renders a page body: plain markdown, interrupted by `:::` blocks.
fn render_body(src: &str, credits: &BTreeMap<String, Credit>, root: &str) -> Res<String> {
    let mut out = String::new();
    let mut prose = String::new();
    let mut block: Option<(String, String, String, usize)> = None; // name, arg, text, line

    for (n, line) in src.lines().enumerate() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(":::") {
            let rest = rest.trim();
            match (block.take(), rest.is_empty()) {
                (Some((name, arg, text, _)), true) => {
                    out.push_str(&render_block(&name, &arg, &text, credits, root)?);
                }
                (None, false) => {
                    out.push_str(&md(&prose));
                    prose.clear();
                    let (name, arg) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
                    block = Some((name.to_string(), arg.trim().to_string(), String::new(), n + 1));
                }
                (Some((name, ..)), false) => {
                    return Err(format!("line {}: `::: {rest}` opened inside `::: {name}`; blocks do not nest", n + 1));
                }
                (None, true) => return Err(format!("line {}: `:::` closes nothing", n + 1)),
            }
            continue;
        }
        let target = match &mut block {
            Some((_, _, text, _)) => text,
            None => &mut prose,
        };
        target.push_str(line);
        target.push('\n');
    }
    if let Some((name, _, _, line)) = block {
        return Err(format!("line {line}: `::: {name}` is never closed"));
    }
    out.push_str(&md(&prose));
    Ok(out)
}

fn render_block(name: &str, arg: &str, text: &str, credits: &BTreeMap<String, Credit>, root: &str) -> Res<String> {
    let step = |label: &str| {
        format!("<section class=\"step step-{name}\"><p class=\"step-label\">{label}</p>\n{}</section>\n", md(text))
    };
    Ok(match name {
        "figure" => {
            let c = credits
                .get(arg)
                .ok_or_else(|| format!("figure `{arg}` has no entry in credits.toml"))?;
            format!(
                "<figure class=\"photo\"><img src=\"{root}assets/img/{}\" alt=\"{}\">\n\
                 <figcaption>{}<p class=\"credit\">{}: {}</p></figcaption></figure>\n",
                esc(&c.file), esc(&c.alt), md(text), esc(c.kind.as_deref().unwrap_or("Photo")), credit_line(c)
            )
        }
        "tehon" => step("<span lang=\"ja\">手本</span> tehon · the model"),
        "copy" => step("your copy"),
        "vary" => step("your variation"),
        "master" => format!("<aside class=\"master\"><p class=\"step-label\">the master</p>\n{}</aside>\n", md(text)),
        other => return Err(format!("unknown block `::: {other}` (known: figure, tehon, copy, vary, master)")),
    })
}

// ---------------------------------------------------------------- templates

fn shell(title: &str, root: &str, crumb: &str, main: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{title}</title>\n\
         <link rel=\"stylesheet\" href=\"{root}assets/css/terakoya.css\">\n\
         <script type=\"module\" src=\"{root}assets/js/soroban.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/letters.js\"></script>\n\
         </head>\n<body>\n\
         <header class=\"site\"><a class=\"home\" href=\"{root}index.html\"><span lang=\"ja\">寺子屋</span> terakoya</a>{crumb}</header>\n\
         <main>\n{main}</main>\n\
         <footer class=\"site\"><a href=\"{root}credits.html\">image credits</a></footer>\n\
         </body>\n</html>\n"
    )
}

fn page_html(page: &Page, subject: &Subject, prev: Option<&Page>, next: Option<&Page>) -> String {
    let link = |p: Option<&Page>, class: &str, label: &str| match p {
        Some(p) => format!(
            "<a class=\"{class}\" href=\"../{}\"><span class=\"dir\">{label}</span> {}</a>",
            p.href,
            esc(&p.front.title)
        ),
        None => format!("<span class=\"{class}\"></span>"),
    };
    let crumb = format!(
        "<span class=\"crumb\"><span lang=\"ja\">{}</span> {}</span>",
        esc(&subject.kanji),
        esc(&subject.name)
    );
    let main = format!(
        "<article class=\"page\">\n<h1>{}</h1>\n<p class=\"lede\">{}</p>\n{}</article>\n\
         <nav class=\"pager\">{}{}</nav>\n",
        esc(&page.front.title),
        esc(&page.front.summary),
        page.body,
        link(prev, "prev", "back"),
        link(next, "next", "next page"),
    );
    shell(&format!("{} · terakoya", esc(&page.front.title)), "../", &crumb, &main)
}

fn index_html(subjects: &[Subject], pages: &[Page]) -> String {
    let mut main = String::from(
        "<article class=\"page\">\n<h1><span lang=\"ja\">寺子屋</span> the terakoya</h1>\n\
         <p class=\"lede\">Letters, numbers, and the first strokes. The school at the foot of the path.</p>\n",
    );
    for (i, s) in subjects.iter().enumerate() {
        main.push_str(&format!(
            "<section class=\"subject\"><h2><span lang=\"ja\">{}</span> {}</h2>\n<p>{}</p>\n",
            esc(&s.kanji),
            esc(&s.title),
            esc(&s.summary)
        ));
        let mine: Vec<&Page> = pages.iter().filter(|p| p.subject == i).collect();
        if mine.is_empty() {
            main.push_str("<p class=\"ahead\">pages not yet written</p>\n");
        } else {
            main.push_str("<ol class=\"copybook\">\n");
            for p in mine {
                main.push_str(&format!(
                    "<li><a href=\"{}\">{}</a><span class=\"summary\">{}</span></li>\n",
                    p.href,
                    esc(&p.front.title),
                    esc(&p.front.summary)
                ));
            }
            main.push_str("</ol>\n");
        }
        main.push_str("</section>\n");
    }
    main.push_str("</article>\n");
    shell("terakoya", "", "", &main)
}

fn credits_html(credits: &BTreeMap<String, Credit>) -> String {
    let mut main = String::from(
        "<article class=\"page\">\n<h1>Image credits</h1>\n\
         <p class=\"lede\">Every photograph and chart in the terakoya, who made it, and the terms it is shared under.</p>\n",
    );
    for c in credits.values() {
        main.push_str(&format!(
            "<figure class=\"photo small\"><img src=\"assets/img/{}\" alt=\"{}\">\n\
             <figcaption><p class=\"credit\">{}</p></figcaption></figure>\n",
            esc(&c.file),
            esc(&c.alt),
            credit_line(c)
        ));
    }
    main.push_str("</article>\n");
    shell("Image credits · terakoya", "", "", &main)
}

// ---------------------------------------------------------------- helpers

/// `01-beads` becomes `beads`.
fn strip_order(name: &str) -> &str {
    match name.split_once('-') {
        Some((n, rest)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => rest,
        _ => name,
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn at(path: &Path, e: impl std::fmt::Display) -> String {
    format!("{}: {e}", path.display())
}

fn read(path: &Path) -> Res<String> {
    fs::read_to_string(path).map_err(|e| at(path, e))
}

fn read_toml<T: serde::de::DeserializeOwned>(path: &Path) -> Res<T> {
    toml::from_str(&read(path)?).map_err(|e| at(path, e))
}

fn write(path: &Path, text: &str) -> Res<()> {
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| at(path, e))?;
    fs::write(path, text).map_err(|e| at(path, e))
}

fn copy_dir(from: &Path, to: &Path) -> Res<()> {
    fs::create_dir_all(to).map_err(|e| at(to, e))?;
    for entry in fs::read_dir(from).map_err(|e| at(from, e))? {
        let entry = entry.map_err(|e| at(from, e))?;
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        if src.is_dir() {
            copy_dir(&src, &dst)?;
        } else {
            fs::copy(&src, &dst).map_err(|e| at(&src, e))?;
        }
    }
    Ok(())
}
