//! The terakoya's site builder.
//!
//! Reads `pages/` (markdown with a TOML front matter), `credits.toml` and
//! `assets/`, and writes a static site to `dist/`. No network, no runtime
//! dependencies: the output is plain files any web server can hand out.
//!
//! `pages/subjects.toml` names the school's paths and the subjects on each.
//! The front page is where a reader chooses a path, and each path has a page
//! of its own that lists its subjects and pages.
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
//!
//! ::: oku real-stack
//! A line to say what is behind the door. Leave it out to use the room's summary.
//! :::
//! ```
//!
//! The last of those is a door to an oku room (奥, the inner part of a house):
//! a page in `pages/oku/` for the curious, off the path. A room is in no
//! subject, has no place in the pager, the copybook or the letter, and is
//! reached only through doors, each of which it leads back to. Nothing on the
//! path may depend on one. Rooms may hold doors to deeper rooms.
//!
//! A page that differs by programming language is written once per brush, as
//! sibling files: `01-naming.python.md` and `01-naming.rust.md`. Both are
//! built; the reader's chosen brush decides which one the pager leads to. A
//! page may also be written for one brush only, where the languages part
//! ways; readers holding the other brush are led past it.
//!
//! The build fails if a figure has no entry in `credits.toml`, or if an image
//! sits in `assets/img/` without one. An image without a credit never ships.

use pulldown_cmark::{html, Options, Parser};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

type Res<T> = Result<T, String>;

/// The brushes a page may be written for, with the names shown to readers.
const BRUSHES: [(&str, &str); 2] = [("python", "Python"), ("rust", "Rust")];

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
    #[serde(rename = "path")]
    ways: Vec<Way>,
    subject: Vec<Subject>,
}

/// A path through the school (`[[path]]` in `subjects.toml`): the first
/// path, or a branch off it that leads to one dojo's door. Called a way
/// here, since `Path` is taken.
#[derive(Deserialize)]
struct Way {
    /// Names the path in addresses and in each subject's `path`.
    id: String,
    kanji: String,
    name: String,
    title: String,
    summary: String,
    /// What its reader should already have.
    assumes: String,
    /// Where it ends.
    leads: String,
    /// A further line to show with it.
    note: Option<String>,
    /// For a branch: the words of its letter of introduction, in markdown.
    /// They go between the letter's opening and its close, and say what
    /// its carrier practised. A branch without them has no letter. The
    /// first path's letter differs by brush, and is written in
    /// `letter_html`.
    letter: Option<String>,
    /// For a branch with a letter: whom the letter is addressed to.
    letter_to: Option<String>,
}

#[derive(Deserialize)]
struct Subject {
    dir: String,
    /// The `id` of the path this subject belongs to.
    path: String,
    /// Which of the ways that is. Worked out when the file is read.
    #[serde(skip)]
    way: usize,
    kanji: String,
    name: String,
    title: String,
    summary: String,
    /// A subject its path's readers may walk past: every page of it is a
    /// side path, and the path's letter does not wait for it.
    #[serde(default)]
    side_path: bool,
}

#[derive(Deserialize)]
struct Front {
    title: String,
    summary: String,
    /// A side path: a page the reader may walk past without losing the thread.
    #[serde(default)]
    side_path: bool,
    /// A page to look things up in, with nothing on it to practise. It has
    /// its place in the pager and the lists, but it is no page of the
    /// copybook: it is never filled, counted or reported.
    #[serde(default)]
    reference: bool,
}

/// An oku room: a page off the path, reached through doors (`::: oku name`).
struct Room {
    front: Front,
    body: String,
}

struct Page {
    /// The brush this page is written for, or `None` if it has no code in it.
    lang: Option<&'static str>,
    /// Path below `dist/`, e.g. `beads/the-bit.html`.
    href: String,
    front: Front,
    body: String,
}

/// One place in the reading order: a page, or the same page once per brush.
struct Slot {
    subject: usize,
    key: String,
    variants: Vec<usize>,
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
    let ways = subjects.ways;
    let mut subjects = subjects.subject;
    if ways.is_empty() {
        return Err("pages/subjects.toml: there is no [[path]]".into());
    }
    for (i, way) in ways.iter().enumerate() {
        if !way.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') || way.id.is_empty() {
            return Err(format!("pages/subjects.toml: a path's id may hold only small letters, digits and hyphens, and `{}` does not", way.id));
        }
        if ways[..i].iter().any(|w| w.id == way.id) {
            return Err(format!("pages/subjects.toml: two paths are called `{}`", way.id));
        }
    }
    for way in &ways[1..] {
        if way.letter.is_some() != way.letter_to.is_some() {
            return Err(format!("pages/subjects.toml: the path `{}` needs both `letter` and `letter_to`, or neither", way.id));
        }
    }
    if ways[0].letter.is_some() {
        return Err("pages/subjects.toml: the first path's letter is written in the builder, since it differs by brush".into());
    }
    for subject in &mut subjects {
        subject.way = ways.iter().position(|w| w.id == subject.path).ok_or_else(|| {
            format!("pages/subjects.toml: `{}` is on the path `{}`, and there is no such path", subject.dir, subject.path)
        })?;
    }

    // The rooms are read twice over: their front matter first, because a
    // door shows its room's summary and a room may hold doors itself.
    let mut room_src: BTreeMap<String, (PathBuf, Front, String)> = BTreeMap::new();
    let oku = root.join("pages/oku");
    if let Ok(rd) = fs::read_dir(&oku) {
        for file in rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "md")) {
            let src = read(&file)?;
            let (front, body_src) = split_front(&src).map_err(|e| at(&file, e))?;
            let front: Front = toml::from_str(front).map_err(|e| at(&file, e))?;
            let name = file.file_stem().unwrap().to_string_lossy().into_owned();
            if name == "index" {
                return Err(at(&file, "`index` is the list of the rooms, so no room may be called that"));
            }
            if !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
                return Err(at(&file, "a room's file name may hold only small letters, digits and hyphens (rooms are not written per brush)"));
            }
            room_src.insert(name, (file, front, body_src.to_string()));
        }
    }
    let summaries: BTreeMap<String, String> =
        room_src.iter().map(|(name, (_, front, _))| (name.clone(), front.summary.clone())).collect();
    let mut rooms: BTreeMap<String, Room> = BTreeMap::new();
    for (name, (file, front, body_src)) in room_src {
        let body = render_body(&body_src, &credits, &summaries, "../").map_err(|e| at(&file, e))?;
        rooms.insert(name, Room { front, body });
    }

    let mut pages: Vec<Page> = Vec::new();
    let mut slots: Vec<Slot> = Vec::new();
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
            let mut front: Front = toml::from_str(front).map_err(|e| at(&file, e))?;
            front.side_path |= subject.side_path;
            let body = render_body(body_src, &credits, &summaries, "../").map_err(|e| at(&file, e))?;

            let stem = file.file_stem().unwrap().to_string_lossy().into_owned();
            let (key, lang) = match stem.rsplit_once('.') {
                Some((key, lang)) => {
                    let known = BRUSHES.iter().find(|(id, _)| *id == lang).ok_or_else(|| {
                        at(&file, format!("unknown brush `{lang}` in the file name"))
                    })?;
                    (key.to_string(), Some(known.0))
                }
                None => (stem.clone(), None),
            };
            let href = match lang {
                Some(lang) => format!("{}/{}.{lang}.html", strip_order(&subject.dir), strip_order(&key)),
                None => format!("{}/{}.html", strip_order(&subject.dir), strip_order(&key)),
            };

            let index = pages.len();
            pages.push(Page { lang, href, front, body });
            match slots.last_mut() {
                Some(slot) if slot.subject == i && slot.key == key => slot.variants.push(index),
                _ => slots.push(Slot { subject: i, key, variants: vec![index] }),
            }
        }
    }
    for slot in &slots {
        let mixed = slot.variants.len() > 1 && slot.variants.iter().any(|&p| pages[p].lang.is_none());
        if mixed {
            return Err(format!(
                "pages/{}/{}: written both with and without a brush; pick one",
                subjects[slot.subject].dir, slot.key
            ));
        }
    }

    let dist = root.join("dist");
    if dist.exists() {
        fs::remove_dir_all(&dist).map_err(|e| at(&dist, e))?;
    }
    copy_dir(&root.join("assets"), &dist.join("assets"))?;

    // The questions come first: the last page of a subject that has any
    // offers its reader a look at them.
    let placement: PlacementFile = read_toml(&root.join("pages/placement.toml"))?;
    let (placement, sheets) = placement_html(&placement, &subjects, &slots, &pages)
        .map_err(|e| format!("pages/placement.toml: {e}"))?;
    let checked: Vec<usize> = sheets.iter().map(|(subject, _)| *subject).collect();

    for (s, slot) in slots.iter().enumerate() {
        for &p in &slot.variants {
            let html = page_html(p, s, &slots, &pages, &subjects[slot.subject], &ways, &checked);
            write(&dist.join(&pages[p].href), &html)?;
        }
    }
    for (name, room) in &rooms {
        let html = room_html(name, room, &rooms, &pages).map_err(|e| format!("pages/oku/{name}.md: {e}"))?;
        write(&dist.join(format!("oku/{name}.html")), &html)?;
    }
    for (subject, questions) in &sheets {
        let html = selfcheck_html(*subject, questions, &subjects, &ways, &slots, &pages);
        write(&dist.join(selfcheck_href(&subjects[*subject])), &html)?;
    }
    write(&dist.join("index.html"), &index_html(&ways, &subjects, &slots, &pages, &rooms))?;
    // A path with no pages yet is shown on the front page as still to come,
    // and has no page of its own until it has something to list.
    for (w, way) in ways.iter().enumerate().filter(|(w, _)| *w == 0 || way_length(*w, &subjects, &slots, &pages) > 0) {
        write(&dist.join(way_href(way)), &way_html(w, &ways, &subjects, &slots, &pages))?;
    }
    if !rooms.is_empty() {
        write(&dist.join("oku/index.html"), &rooms_html(&rooms))?;
    }
    write(&dist.join("copybook.html"), &copybook_html(&ways, &subjects, &slots, &pages))?;
    write(&dist.join("letter.html"), &letter_html(&ways))?;
    write(&dist.join("manifest.json"), &manifest_json(&ways, &subjects, &slots, &pages))?;
    write(&dist.join("placement.html"), &placement)?;
    write(&dist.join("credits.html"), &credits_html(&credits))?;
    Ok(pages.len() + rooms.len())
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
fn render_body(src: &str, credits: &BTreeMap<String, Credit>, rooms: &BTreeMap<String, String>, root: &str) -> Res<String> {
    let mut out = String::new();
    let mut prose = String::new();
    let mut block: Option<(String, String, String, usize)> = None; // name, arg, text, line

    for (n, line) in src.lines().enumerate() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(":::") {
            let rest = rest.trim();
            match (block.take(), rest.is_empty()) {
                (Some((name, arg, text, _)), true) => {
                    out.push_str(&render_block(&name, &arg, &text, credits, rooms, root).map_err(|e| format!("line {}: {e}", n + 1))?);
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

fn render_block(
    name: &str,
    arg: &str,
    text: &str,
    credits: &BTreeMap<String, Credit>,
    rooms: &BTreeMap<String, String>,
    root: &str,
) -> Res<String> {
    let step = |label: &str| {
        format!("<section class=\"step step-{name}\"><p class=\"step-label\">{label}</p>\n{}</section>\n", md(text))
    };
    Ok(match name {
        "figure" => {
            let c = credits
                .get(arg)
                .ok_or_else(|| format!("figure `{arg}` has no entry in credits.toml"))?;
            format!(
                "<figure class=\"photo fig-{arg}\"><img src=\"{root}assets/img/{}\" alt=\"{}\">\n\
                 <figcaption>{}<p class=\"credit\">{}: {}</p></figcaption></figure>\n",
                esc(&c.file),
                esc(&c.alt),
                md(text),
                esc(c.kind.as_deref().unwrap_or("Photo")),
                credit_line(c)
            )
        }
        "tehon" => step("<span lang=\"ja\">手本</span> tehon · the model"),
        "copy" => step("your copy"),
        "vary" => step("your variation"),
        "master" => format!("<aside class=\"master\"><p class=\"step-label\">the master</p>\n{}</aside>\n", md(text)),
        "oku" => {
            let summary = rooms.get(arg).ok_or_else(|| format!("`::: oku {arg}`: there is no pages/oku/{arg}.md"))?;
            let words = if text.trim().is_empty() { esc(summary) } else { md_inline(text.trim()) };
            door_html(arg, &words, root)
        }
        other => return Err(format!("unknown block `::: {other}` (known: figure, tehon, copy, vary, master, oku)")),
    })
}

// ---------------------------------------------------------------- oku

/// A door: the seal and a line of words, which lead to a room. Its id is
/// where the room's way back returns to. `assets/js/oku.js` adds to the link
/// where the reader came from.
fn door_html(room: &str, words: &str, root: &str) -> String {
    format!(
        "<aside class=\"oku-door\" id=\"{}\"><a href=\"{root}oku/{room}.html\">\
         <span class=\"oku-seal\" lang=\"ja\" aria-hidden=\"true\">奥</span>\
         <span class=\"oku-words\"><span class=\"oku-label\">oku · an inner room</span> {words}</span></a></aside>\n",
        door_id(room)
    )
}

fn door_id(room: &str) -> String {
    format!("door-{room}")
}

/// A room's page. Its ways back are every place that holds a door to it;
/// `assets/js/oku.js` keeps only the one the reader came through.
fn room_html(name: &str, room: &Room, rooms: &BTreeMap<String, Room>, pages: &[Page]) -> Res<String> {
    let holds = |body: &str| body.contains(&format!("id=\"{}\"", door_id(name)));
    let mut ways = String::new();
    for page in pages.iter().filter(|page| holds(&page.body)) {
        let lang = page.lang.map(|l| format!(" data-lang=\"{l}\"")).unwrap_or_default();
        ways.push_str(&format!(
            "<a class=\"prev\" data-from=\"{}\"{lang} href=\"../{}#{}\"><span class=\"dir\">back to the path</span> {}</a>",
            page_id(page),
            page.href,
            door_id(name),
            esc(&page.front.title)
        ));
    }
    for (other, from) in rooms.iter().filter(|(other, from)| *other != name && holds(&from.body)) {
        ways.push_str(&format!(
            "<a class=\"prev\" data-from=\"oku/{other}\" data-room href=\"{other}.html#{}\"><span class=\"dir\">back to the room before</span> {}</a>",
            door_id(name),
            esc(&from.front.title)
        ));
    }
    if ways.is_empty() {
        return Err("no page has a door to this room (`::: oku name`), so nobody could reach it or get back".into());
    }
    let main = format!(
        "<article class=\"page oku-room\" data-room=\"oku/{name}\">\n\
         <p class=\"oku-mark\"><span class=\"oku-seal\" lang=\"ja\" aria-hidden=\"true\">奥</span> \
         <span class=\"oku-label\">oku · an inner room</span></p>\n\
         <h1>{}</h1>\n<p class=\"lede\">{}</p>\n\
         <p class=\"oku-note\">This room is off the path, for the curious. Nothing later depends on it, \
         and nothing in it goes in your copybook. Stay as long as you like.</p>\n\
         {}</article>\n<nav class=\"pager oku-ways\">{ways}</nav>\n",
        esc(&room.front.title),
        esc(&room.front.summary),
        room.body,
    );
    Ok(shell(&format!("{} · terakoya", esc(&room.front.title)), "../", None, OKU_CRUMB, &main))
}

/// Every room, on a page of its own (`oku/index.html`).
fn rooms_html(rooms: &BTreeMap<String, Room>) -> String {
    let items: String = rooms
        .iter()
        .map(|(name, room)| {
            format!(
                "<li><a href=\"{name}.html\">{}</a><span class=\"summary\">{}</span></li>\n",
                esc(&room.front.title),
                esc(&room.front.summary)
            )
        })
        .collect();
    let main = format!(
        "<article class=\"page oku-list\">\n\
         <p class=\"oku-mark\"><span class=\"oku-seal\" lang=\"ja\" aria-hidden=\"true\">奥</span> \
         <span class=\"oku-label\">oku · the inner rooms</span></p>\n\
         <h1>Oku: the inner rooms</h1>\n\
         <p class=\"lede\">Rooms off the path, for the curious.</p>\n\
         <p>You will pass their doors as you go, and each is best entered from its door, where its \
         question comes up. None is required, nothing later depends on any of them, and nothing in \
         them goes in your copybook.</p>\n<ul>\n{items}</ul>\n</article>\n"
    );
    shell("Oku: the inner rooms · terakoya", "../", None, OKU_CRUMB, &main)
}

/// The header's note of where a room is: a way to the list of them all.
const OKU_CRUMB: &str = "<a class=\"crumb\" href=\"index.html\"><span lang=\"ja\">奥</span> oku</a>";

// ---------------------------------------------------------------- templates

fn brush_name(lang: &str) -> &'static str {
    BRUSHES.iter().find(|(id, _)| *id == lang).map(|(_, name)| *name).unwrap_or("")
}

/// `lang` is the brush of the page being written, if it has one. Opening such
/// a page is how a reader chooses their brush; it is remembered for the pager.
fn shell(title: &str, root: &str, lang: Option<&str>, crumb: &str, main: &str) -> String {
    let choose = match lang {
        Some(lang) => format!("b=\"{lang}\";localStorage.setItem(\"brush\",b);"),
        None => String::new(),
    };
    format!(
        "<!doctype html>\n<html lang=\"en\" data-brush=\"python\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{title}</title>\n\
         <script>try{{var b=localStorage.getItem(\"brush\");{choose}if(b)document.documentElement.dataset.brush=b}}catch(e){{}}</script>\n\
         <link rel=\"stylesheet\" href=\"{root}assets/css/terakoya.css\">\n\
         <script type=\"module\" src=\"{root}assets/js/soroban.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/letters.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/trace.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/desk.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/term.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/cell.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/copybook.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/placement.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/selfcheck.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/letter.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/oku.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/core.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/beadwork.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/utf8.js\"></script>\n\
         <script type=\"module\" src=\"{root}assets/js/scene.js\"></script>\n\
         </head>\n<body>\n\
         <header class=\"site\"><a class=\"home\" href=\"{root}index.html\"><span lang=\"ja\">寺子屋</span> terakoya</a>{crumb}\
         <a class=\"book\" href=\"{root}copybook.html\">your copybook</a></header>\n\
         <main>\n{main}</main>\n\
         <footer class=\"site\"><a href=\"{root}credits.html\">image credits</a></footer>\n\
         </body>\n</html>\n"
    )
}

/// The nearest page before or after slot `s` that a reader holding `lang` can
/// read: a page written for that brush, or one written for no brush at all.
/// Slots that exist only for another brush are stepped over.
fn neighbour(slots: &[Slot], pages: &[Page], s: usize, forward: bool, lang: &str) -> Option<usize> {
    let fits = |slot: &Slot| slot.variants.iter().copied().find(|&p| pages[p].lang.is_none_or(|l| l == lang));
    if forward {
        slots[s + 1..].iter().find_map(fits)
    } else {
        slots[..s].iter().rev().find_map(fits)
    }
}

/// The pager link(s) leading away from a page. A reader on a Rust page is led
/// to the next page a Rust reader can read. A reader on a brushless page gets
/// one link per brush where the brushes part ways, and the stylesheet shows
/// only the one for the brush they last chose.
fn pager_links(s: usize, forward: bool, from: &Page, slots: &[Slot], pages: &[Page]) -> String {
    let (class, label) = if forward { ("next", "next page") } else { ("prev", "back") };
    let link = |p: usize, brush: &str| {
        format!(
            "<a class=\"{class}\"{brush} href=\"../{}\"><span class=\"dir\">{label}</span> {}</a>",
            pages[p].href,
            esc(&pages[p].front.title)
        )
    };
    let targets: Vec<(&str, Option<usize>)> = match from.lang {
        Some(lang) => vec![(lang, neighbour(slots, pages, s, forward, lang))],
        None => BRUSHES.iter().map(|(lang, _)| (*lang, neighbour(slots, pages, s, forward, lang))).collect(),
    };
    let agreed = targets.iter().all(|(_, p)| *p == targets[0].1);
    let links: String = if agreed {
        targets[0].1.map(|p| link(p, "")).unwrap_or_default()
    } else {
        targets
            .iter()
            .filter_map(|(lang, p)| p.map(|p| link(p, &format!(" data-lang=\"{lang}\""))))
            .collect()
    };
    if links.is_empty() {
        format!("<span class=\"{class}\"></span>")
    } else {
        links
    }
}

/// The header's note of where a page is: its path, which leads to that
/// path's own page, and its subject.
fn crumb(subject: &Subject, ways: &[Way], root: &str) -> String {
    let way = &ways[subject.way];
    format!(
        "<span class=\"crumb\"><a href=\"{root}{}\"><span lang=\"ja\">{}</span> {}</a> · <span lang=\"ja\">{}</span> {}</span>",
        way_href(way),
        esc(&way.kanji),
        esc(&way.name),
        esc(&subject.kanji),
        esc(&subject.name)
    )
}

fn page_html(p: usize, s: usize, slots: &[Slot], pages: &[Page], subject: &Subject, ways: &[Way], checked: &[usize]) -> String {
    let slot = &slots[s];
    let page = &pages[p];
    // Is this the last page of the subject for the reader who is on it? A
    // later page written only for the other brush does not count.
    let more = slots[s + 1..].iter().any(|later| {
        later.subject == slot.subject
            && later.variants.iter().any(|&v| {
                !pages[v].front.reference && (page.lang.is_none() || pages[v].lang.is_none() || pages[v].lang == page.lang)
            })
    });
    let offer = if !more && checked.contains(&slot.subject) {
        format!(
            "<aside class=\"self-check\"><p>That is the last page of <em>{}</em>. If you would like to, \
             <a href=\"../{}\">check yourself</a> before going on. It is not marked and not kept, \
             and nobody sees it but you.</p></aside>\n",
            esc(&subject.name),
            selfcheck_href(subject)
        )
    } else {
        String::new()
    };
    let crumb = crumb(subject, ways, "../");
    let brushes = match page.lang {
        Some(lang) => {
            let others: String = slot
                .variants
                .iter()
                .filter(|&&q| q != p)
                .filter_map(|&q| pages[q].lang.map(|l| (q, l)))
                .map(|(q, l)| format!(" · <a href=\"../{}\">switch to {}</a>", pages[q].href, brush_name(l)))
                .collect();
            format!("<p class=\"brush\">brush: <strong>{}</strong>{others}</p>\n", brush_name(lang))
        }
        None => String::new(),
    };
    let side = if page.front.reference {
        "<p class=\"side-path\">for looking things up</p>\n"
    } else if page.front.side_path {
        "<p class=\"side-path\">a side path</p>\n"
    } else {
        ""
    };
    // A page of the copybook says which. A reference page is not one.
    let mark = if page.front.reference { String::new() } else { format!(" data-page=\"{}\"", page_id(page)) };
    let main = format!(
        "<article class=\"page\"{mark}>\n{side}<h1>{}</h1>\n<p class=\"lede\">{}</p>\n{brushes}{}</article>\n{offer}\
         <nav class=\"pager\">{}{}</nav>\n",
        esc(&page.front.title),
        esc(&page.front.summary),
        page.body,
        pager_links(s, false, page, slots, pages),
        pager_links(s, true, page, slots, pages),
    );
    shell(&format!("{} · terakoya", esc(&page.front.title)), "../", page.lang, &crumb, &main)
}

/// What the copybook calls a page: its address without `.html`.
fn page_id(page: &Page) -> &str {
    page.href.strip_suffix(".html").unwrap_or(&page.href)
}

/// A link to a page, carrying what the copybook script needs to mark it.
fn page_link(page: &Page, text: &str) -> String {
    let lang = page.lang.map(|l| format!(" data-lang=\"{l}\"")).unwrap_or_default();
    if page.front.reference {
        return format!("<a href=\"{}\">{text}</a>", page.href);
    }
    let side = if page.front.side_path { " data-side" } else { "" };
    format!("<a href=\"{}\" data-page=\"{}\"{lang}{side}>{text}</a>", page.href, page_id(page))
}

/// The subjects of one path and their pages, in order, under headings of
/// the level `h`. A path's own page and the copybook share it.
///
/// Both print the path's own heading just above this list. A path with one
/// subject of the same character and title would say it twice, so that
/// subject goes without a heading; and without its summary too where the
/// path's own, just printed (`said`), is word for word the same.
fn page_list(way: usize, h: u8, said: Option<&str>, ways: &[Way], subjects: &[Subject], slots: &[Slot], pages: &[Page]) -> String {
    let mut main = String::new();
    let alone = subjects.iter().filter(|s| s.way == way).count() == 1;
    for (i, s) in subjects.iter().enumerate().filter(|(_, s)| s.way == way) {
        let echo = alone && s.kanji == ways[way].kanji && s.title == ways[way].title;
        main.push_str("<section class=\"subject\">");
        if !echo {
            main.push_str(&format!("<h{h}><span lang=\"ja\">{}</span> {}</h{h}>\n", esc(&s.kanji), esc(&s.title)));
        }
        if !(echo && said == Some(s.summary.as_str())) {
            main.push_str(&format!("<p>{}</p>\n", esc(&s.summary)));
        }
        let mine: Vec<&Slot> = slots.iter().filter(|slot| slot.subject == i).collect();
        if mine.is_empty() {
            main.push_str("<p class=\"ahead\">pages not yet written</p>\n");
        } else {
            main.push_str("<ol class=\"copybook\">\n");
            for slot in mine {
                let first = &pages[slot.variants[0]];
                let links = if first.lang.is_none() {
                    page_link(first, &esc(&first.front.title))
                } else {
                    // The title shown is the first variant's; variants share titles.
                    let each: Vec<String> = slot
                        .variants
                        .iter()
                        .map(|&p| page_link(&pages[p], brush_name(pages[p].lang.unwrap_or(""))))
                        .collect();
                    format!("{} <span class=\"brushes\">{}</span>", esc(&first.front.title), each.join(" · "))
                };
                let side = if first.front.reference {
                    " <span class=\"side-path\">for looking things up</span>"
                } else if first.front.side_path {
                    " <span class=\"side-path\">a side path</span>"
                } else {
                    ""
                };
                main.push_str(&format!(
                    "<li>{links}{side}<span class=\"summary\">{}</span></li>\n",
                    esc(&first.front.summary)
                ));
            }
            main.push_str("</ol>\n");
        }
        main.push_str("</section>\n");
    }
    main
}

/// Where a path's own page lives, below `dist/`.
fn way_href(way: &Way) -> String {
    format!("path-{}.html", way.id)
}

/// How much of a path is written: its pages, not counting those that are
/// only for looking things up.
fn way_length(way: usize, subjects: &[Subject], slots: &[Slot], pages: &[Page]) -> usize {
    slots.iter().filter(|slot| subjects[slot.subject].way == way && !pages[slot.variants[0]].front.reference).count()
}

/// What a path assumes and where it leads, with its note if it has one.
fn way_facts(way: &Way) -> String {
    let note = way.note.as_ref().map(|n| format!("<p class=\"way-note\">{}</p>\n", esc(n))).unwrap_or_default();
    format!(
        "<dl class=\"way-facts\">\n<div><dt>Assumes</dt><dd>{}</dd></div>\n\
         <div><dt>Leads to</dt><dd>{}</dd></div>\n</dl>\n{note}",
        esc(&way.assumes),
        esc(&way.leads)
    )
}

/// The front page: the foot of the path, where a student chooses their way.
/// The first path stands alone at the top, and the branches follow it.
fn index_html(ways: &[Way], subjects: &[Subject], slots: &[Slot], pages: &[Page], rooms: &BTreeMap<String, Room>) -> String {
    let card = |w: usize| {
        let way = &ways[w];
        let n = way_length(w, subjects, slots, pages);
        let length = match n {
            0 => String::new(),
            1 => "<p class=\"way-length\">1 page</p>\n".to_string(),
            n => format!("<p class=\"way-length\">{n} pages</p>\n"),
        };
        // The subjects are named only where there are several to name.
        let mine: Vec<&Subject> = subjects.iter().filter(|s| s.way == w).collect();
        let named = if mine.len() > 1 {
            let each: Vec<String> = mine
                .iter()
                .map(|s| format!("<span lang=\"ja\">{}</span> {}", esc(&s.kanji), esc(&s.name)))
                .collect();
            format!("<p class=\"way-subjects\">{}</p>\n", each.join(" · "))
        } else {
            String::new()
        };
        format!(
            "<section class=\"way{}\">\n<span class=\"way-kanji\" lang=\"ja\" aria-hidden=\"true\">{}</span>\n\
             <div class=\"way-body\">\n<h2>{}</h2>\n<p class=\"way-summary\">{}</p>\n{named}{}{length}</div>\n</section>\n",
            if n == 0 { " way-ahead" } else { "" },
            esc(&way.kanji),
            // A path with nothing written is named, and leads nowhere yet.
            if n == 0 && w != 0 { esc(&way.title) } else { format!("<a href=\"{}\">{}</a>", way_href(way), esc(&way.title)) },
            esc(&way.summary),
            way_facts(way),
        )
    };
    let written = |w: &usize| way_length(*w, subjects, slots, pages) > 0;
    let open: String = (1..ways.len()).filter(written).map(card).collect();
    let ahead: String = (1..ways.len()).filter(|w| !written(w)).map(card).collect();
    let open = if open.is_empty() {
        String::new()
    } else {
        format!(
            "<h2 class=\"ways-head\">The branches</h2>\n\
             <p class=\"ways-note\">Each branch leaves the first path and climbs to the door of one dojo. \
             Take the ones you need, in the order that suits you. None is locked.</p>\n{open}"
        )
    };
    // What is announced and not yet written: shown, so that a student sees
    // what is coming, and set apart, dimmed, with nothing to follow.
    let ahead = if ahead.is_empty() {
        String::new()
    } else {
        format!(
            "<section class=\"ways-ahead\">\n<h2 class=\"ways-head\">Still to come</h2>\n\
             <p class=\"ways-note\">Branches that are planned and not yet written. \
             There is nothing to open here yet.</p>\n{ahead}</section>\n"
        )
    };
    let branches = format!("{open}{ahead}");
    let oku = if rooms.is_empty() {
        String::new()
    } else {
        "<p class=\"oku-door oku-way\"><a href=\"oku/index.html\">\
         <span class=\"oku-seal\" lang=\"ja\" aria-hidden=\"true\">奥</span>\
         <span><span class=\"oku-label\">oku · the inner rooms</span>\
         Rooms off the path, for the curious. You will pass their doors as you go.</span></a></p>\n"
            .to_string()
    };
    let main = format!(
        "<article class=\"page front\">\n<h1><span lang=\"ja\">寺子屋</span> the terakoya</h1>\n\
         <p class=\"lede\">The school at the foot of the path. Choose where to begin.</p>\n\
         {}\
         <p class=\"door\">Not sure where on the first path to begin? <a href=\"placement.html\">Find your place</a>. \
         <span class=\"placed\" hidden></span></p>\n{branches}{oku}</article>\n",
        card(0),
    );
    shell("terakoya", "", None, "", &main)
}

/// A path's own page: what it is, and its subjects and pages in order.
fn way_html(w: usize, ways: &[Way], subjects: &[Subject], slots: &[Slot], pages: &[Page]) -> String {
    let way = &ways[w];
    let list = page_list(w, 2, Some(&way.summary), ways, subjects, slots, pages);
    let list = if list.is_empty() {
        "<p class=\"ahead\">This path is not yet written.</p>\n".to_string()
    } else {
        list
    };
    let place = if w == 0 {
        "<p class=\"door\">Not sure where to begin? <a href=\"placement.html\">Find your place</a>. \
         <span class=\"placed\" hidden></span></p>\n"
    } else {
        ""
    };
    let main = format!(
        "<article class=\"page way-page\">\n<h1><span lang=\"ja\">{}</span> {}</h1>\n\
         <p class=\"lede\">{}</p>\n{}{place}{list}</article>\n\
         <nav class=\"pager\"><a class=\"prev\" href=\"index.html\"><span class=\"dir\">back</span> The foot of the path</a>\
         <span class=\"next\"></span></nav>\n",
        esc(&way.kanji),
        esc(&way.title),
        esc(&way.summary),
        way_facts(way),
    );
    shell(&format!("{} · terakoya", esc(&way.title)), "", None, "", &main)
}

/// Every page in reading order, for the server: it counts a student's filled
/// pages against this, and refuses reports about pages that do not exist.
fn manifest_json(ways: &[Way], subjects: &[Subject], slots: &[Slot], pages: &[Page]) -> String {
    let list: Vec<serde_json::Value> = slots
        .iter()
        .flat_map(|slot| slot.variants.iter().map(move |&p| (slot.subject, &pages[p])))
        .filter(|(_, page)| !page.front.reference)
        .map(|(subject, page)| {
            serde_json::json!({
                "id": page_id(page),
                "title": page.front.title,
                "subject": subject,
                "path": subjects[subject].way,
                "lang": page.lang,
                "side": page.front.side_path,
            })
        })
        .collect();
    let manifest = serde_json::json!({
        "brushes": BRUSHES,
        // The first of these is the first path. `letter` says whether a
        // letter of introduction is written for those who fill it.
        "paths": ways.iter().enumerate().map(|(w, way)| serde_json::json!({
            "id": way.id,
            "title": way.title,
            "letter": w == 0 || way.letter.is_some(),
        })).collect::<Vec<_>>(),
        "subjects": subjects.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(),
        "pages": list,
    });
    format!("{manifest:#}\n")
}

fn copybook_html(ways: &[Way], subjects: &[Subject], slots: &[Slot], pages: &[Page]) -> String {
    // Path by path, leaving out any that has no pages yet.
    let list: String = ways
        .iter()
        .enumerate()
        .filter(|(w, _)| slots.iter().any(|slot| subjects[slot.subject].way == *w))
        .map(|(w, way)| {
            format!(
                "<section class=\"book-way\" data-way=\"{}\"{}><h2><span lang=\"ja\">{}</span> {}</h2>\n{}{}</section>\n",
                way.id,
                if w == 0 { " data-first" } else { "" },
                esc(&way.kanji),
                esc(&way.title),
                // A branch is counted by itself; the first path's count is
                // at the head of the book, once for each brush.
                if w == 0 { "" } else { "<p class=\"way-count\"><span class=\"count\"></span></p>\n" },
                page_list(w, 3, None, ways, subjects, slots, pages)
            )
        })
        .collect();
    let lengths: String = BRUSHES
        .iter()
        .map(|(id, name)| {
            format!("<p class=\"length\" data-length=\"{id}\">The first path, with the {name} brush: <span class=\"count\"></span></p>\n")
        })
        .collect();
    let main = format!(
        "<article class=\"page book\">\n<h1>Your copybook</h1>\n\
         <p class=\"lede\">Pages filled, and pages ahead. Nothing here is marked or scored.</p>\n\
         <p>A page is filled when you have done its copy and its variations. A page you have filled \
         stays filled, and you may practise it again whenever you like.</p>\n\
         <section class=\"cover\" hidden>\n\
         <p class=\"cover-fixed\" hidden>This copybook is kept for <strong class=\"cover-name\"></strong>.</p>\n\
         <form class=\"cover-form\" hidden><label>Whose copybook is this? \
         <input type=\"text\" name=\"name\" maxlength=\"40\" autocomplete=\"off\" spellcheck=\"false\"></label> \
         <button type=\"submit\">Write it on the cover</button> \
         <span class=\"cover-note\" role=\"status\"></span></form>\n</section>\n\
         {lengths}\
         <p class=\"letter-due\" hidden>A letter of introduction has been written for you. \
         <a href=\"letter.html\">Read it</a>.</p>\n\
         <p class=\"key\"><span class=\"page-filled\">filled</span> <span class=\"page-begun\">begun</span> \
         <span class=\"page-ahead\">ahead</span></p>\n{}\
         <section class=\"keeping\"><h2>Where this is kept</h2>\n\
         <p>For now your copybook is kept by this browser, on this machine. Another machine, or another \
         browser, will not have it, and clearing the browser's stored data loses it.</p>\n\
         <p class=\"ledger-note\" hidden>The school also keeps a list of which pages you have begun and \
         filled, under the name on the cover, and your teacher can read that list. It holds no marks, and \
         nothing you wrote.</p>\n\
         <p><button type=\"button\" class=\"fresh-copybook\">Begin a fresh copybook</button></p></section>\n\
         </article>\n",
        list
    );
    shell("Your copybook · terakoya", "", None, "", &main)
}

// ------------------------------------------------------------------- letter

/// The letters of introduction: one for the first path, and one for each
/// branch that has words for it. The page holds every letter's words, each
/// in a `<template id="letter-<path>">`; the script (assets/js/letter.js)
/// asks the server which are due, and fills in the name, the brush and the
/// date. Parts marked `data-lang` are for one brush.
fn letter_html(ways: &[Way]) -> String {
    let branches: String = ways[1..]
        .iter()
        .filter_map(|way| Some((way, way.letter.as_ref()?, way.letter_to.as_ref()?)))
        .map(|(way, words, to)| {
            format!(
                "<template id=\"letter-{}\">\n<section class=\"letter\">\n\
                 <p class=\"letter-head\"><span lang=\"ja\">寺子屋</span><br>A letter of introduction</p>\n\
                 <p>{}</p>\n\
                 <p>This letter is carried by <strong class=\"l-name\"></strong>, who has filled the pages of \
                 <em>{}</em> at the terakoya<span class=\"l-with\">, writing with the <span class=\"l-brush\"></span> brush</span>. \
                 The last page was filled on <span class=\"l-date\"></span>.</p>\n\
                 {}\
                 <p>We did not grade them, and this letter does not rank them. It says only that the pages are \
                 filled, and that they kept at it until they were.</p>\n\
                 <p>Receive them kindly.</p>\n\
                 <p class=\"letter-foot\">The master of the terakoya<span class=\"seal\" lang=\"ja\" aria-hidden=\"true\">寺</span></p>\n\
                 </section>\n</template>\n",
                way.id,
                esc(to),
                esc(&way.title),
                md(words),
            )
        })
        .collect();
    let main = format!("<article class=\"page letter-page\">\n\
        <p class=\"letter-state\" role=\"status\">Asking the school for your letter.</p>\n\
        <template id=\"letter-{first}\">\n<section class=\"letter\">\n\
        <p class=\"letter-head\"><span lang=\"ja\">寺子屋</span><br>A letter of introduction</p>\n\
        <p>To the masters of the dojos, further up the path.</p>\n\
        <p>This letter is carried by <strong class=\"l-name\"></strong>, who has filled a copybook at the \
        terakoya, writing with the <span class=\"l-brush\"></span> brush. The last page was filled on \
        <span class=\"l-date\"></span>.</p>\n\
        <p>They came to learn their letters, their numbers and their first strokes. This is what they \
        practised here, each page by their own hand.</p>\n\
        <ul>\n\
        <li><strong>Beads.</strong> They counted in bits and bytes on the soroban, wrote bytes in hex, \
        and learned that a byte means what its reader decides.</li>\n\
        <li><strong>Names.</strong> They tied names to values, told one kind of value from another, and \
        read their first error messages calmly.</li>\n\
        <li><strong>Strokes.</strong> They wrote statements in order, repeated them, chose between \
        them, and gathered them under a name.</li>\n\
        <li><strong>Shelves.</strong> They learned what memory is, and what the stack and the heap are \
        for. <span data-lang=\"python\">They saw what follows when two names lead to one list.</span>\
        <span data-lang=\"rust\">They learned that every value has one owner, and how a value is lent.</span>\
        <span class=\"l-side\" hidden> They also walked the side path, and wrote a function that calls \
        itself.</span></li>\n\
        <li><strong>The desk.</strong> They sat at a terminal, found their way among files and folders, \
        joined programs with pipes, and ran a program of their own.</li>\n\
        </ul>\n\
        <p>We did not grade them, and this letter does not rank them. It says only that the pages are \
        filled, and that they kept at it until they were.</p>\n\
        <p>They are ready to be asked more. We would begin them at the shell dojo, with the jj dojo \
        after it, and then the hall of their own brush.</p>\n\
        <p>Receive them kindly.</p>\n\
        <p class=\"letter-foot\">The master of the terakoya<span class=\"seal\" lang=\"ja\" aria-hidden=\"true\">寺</span></p>\n\
        </section>\n</template>\n{branches}\
        <p class=\"letter-print\" hidden><button type=\"button\">Print</button></p>\n\
        <p class=\"letter-small\" hidden>A letter is written from the school's record of the pages your \
        browser reported as filled. Showing it to anyone is your choice.</p>\n\
        <noscript><p>The letter needs JavaScript.</p></noscript>\n\
        </article>\n", first = ways[0].id);
    shell("A letter of introduction · terakoya", "", None, "", &main)
}

// ---------------------------------------------------------------- placement

#[derive(Deserialize)]
struct PlacementFile {
    question: Vec<Question>,
}

/// One question of the placement page. It stands for one page of the school:
/// a reader who cannot answer it is sent to begin there.
#[derive(Deserialize)]
struct Question {
    /// `subject-dir/key`, e.g. `01-beads/02-columns`.
    page: String,
    /// Asked only of readers holding this brush. Absent: asked of everyone.
    brush: Option<String>,
    ask: String,
    /// A program to show under the question, as plain text.
    code: Option<String>,
    choices: Vec<String>,
    /// Must be, letter for letter, one of `choices`.
    answer: String,
}

/// Markdown for one line of text, without the paragraph around it.
fn md_inline(src: &str) -> String {
    let html = md(src);
    let html = html.trim();
    html.strip_prefix("<p>").and_then(|h| h.strip_suffix("</p>")).unwrap_or(html).to_string()
}

/// The page, and with it each subject's questions by themselves: the same
/// ones are offered again at the end of the subject (`selfcheck_html`).
fn placement_html(
    file: &PlacementFile,
    subjects: &[Subject],
    slots: &[Slot],
    pages: &[Page],
) -> Res<(String, Vec<(usize, String)>)> {
    let mut sheets = String::new();
    let mut by_subject = Vec::new();
    let mut last = 0;
    for (i, subject) in subjects.iter().enumerate() {
        let mut questions = String::new();
        for (n, q) in file.question.iter().enumerate() {
            let slot = slots
                .iter()
                .position(|slot| format!("{}/{}", subjects[slot.subject].dir, slot.key) == q.page)
                .ok_or_else(|| format!("question {}: there is no page `{}`", n + 1, q.page))?;
            if slots[slot].subject != i {
                continue;
            }
            if slot < last {
                return Err(format!("question {}: `{}` comes before the question above it; keep them in page order", n + 1, q.page));
            }
            last = slot;
            if let Some(b) = &q.brush {
                if !BRUSHES.iter().any(|(id, _)| id == b) {
                    return Err(format!("question {}: unknown brush `{b}`", n + 1));
                }
            }
            let right = q
                .choices
                .iter()
                .position(|c| *c == q.answer)
                .ok_or_else(|| format!("question {}: the answer `{}` is not among the choices", n + 1, q.answer))?;

            // Where to send a reader who cannot answer: the page, per brush.
            let mut targets = String::new();
            for (id, _) in BRUSHES {
                if q.brush.as_deref().is_some_and(|b| b != id) {
                    continue;
                }
                let p = slots[slot]
                    .variants
                    .iter()
                    .copied()
                    .find(|&p| pages[p].lang.is_none_or(|l| l == id))
                    .ok_or_else(|| {
                        format!("question {}: `{}` has no {id} page; give the question `brush`", n + 1, q.page)
                    })?;
                targets.push_str(&format!(" data-href-{id}=\"{}\"", pages[p].href));
            }
            let title = &pages[slots[slot].variants[0]].front.title;
            let lang = q.brush.as_ref().map(|b| format!(" data-lang=\"{b}\"")).unwrap_or_default();
            let code = q.code.as_ref().map(|c| format!("<pre><code>{}</code></pre>\n", esc(c.trim_end()))).unwrap_or_default();
            let mut choices = String::new();
            for (c, choice) in q.choices.iter().enumerate() {
                choices.push_str(&format!(
                    "<label><input type=\"radio\" name=\"q{n}\" value=\"{c}\"> <span>{}</span></label>\n",
                    md_inline(choice)
                ));
            }
            choices.push_str(&format!(
                "<label class=\"unknown\"><input type=\"radio\" name=\"q{n}\" value=\"-1\"> <span>I do not know yet</span></label>\n"
            ));
            questions.push_str(&format!(
                "<fieldset class=\"question\"{lang}{targets} data-title=\"{}\" data-answer=\"{right}\">\n\
                 <legend>{}</legend>\n{code}{choices}</fieldset>\n",
                esc(title),
                md_inline(&q.ask)
            ));
        }
        if questions.is_empty() {
            // Every subject of the first path is asked about. A branch,
            // or a subject that may be walked past, need not be.
            if subject.side_path || subject.way != 0 {
                continue;
            }
            return Err(format!("no question is asked about `{}`", subject.dir));
        }
        by_subject.push((i, questions.clone()));
        sheets.push_str(&format!(
            "<section class=\"sheet\" data-subject=\"{}\" hidden>\n<h2><span lang=\"ja\">{}</span> {}</h2>\n{questions}\
             <p class=\"sheet-note\" role=\"status\"></p>\n\
             <p><button type=\"button\" class=\"sheet-done\">Go on</button></p>\n</section>\n",
            esc(&subject.name),
            esc(&subject.kanji),
            esc(&subject.title)
        ));
    }
    let first = slots.first().map(|slot| pages[slot.variants[0]].href.as_str()).unwrap_or("index.html");
    let brushes: String = BRUSHES
        .iter()
        .map(|(id, name)| format!("<button type=\"button\" class=\"pick-brush\" data-pick=\"{id}\">{name}</button> "))
        .collect();
    let main = format!(
        "<article class=\"page placement\">\n<h1>Find your place</h1>\n\
         <p class=\"lede\">A few questions, to find the page where the school becomes new to you.</p>\n\
         <section class=\"place-start\">\n\
         <p>This is not an examination, and nothing is marked. If you have never written a program, \
         there is nothing to find out: <a href=\"{first}\">begin at the first page</a>.</p>\n\
         <p>Otherwise, the questions follow the school's five subjects in order. They stop at the \
         first thing you do not know yet, and that is where you begin. <strong>I do not know yet</strong> \
         is always an honest answer, and a better one than a guess: a lucky guess sends you past a page \
         you needed.</p>\n\
         <p>Some questions show a program. Choose the brush you mean to learn with.</p>\n\
         <p class=\"brush-choice\">{brushes}</p>\n</section>\n\
         {sheets}\
         <section class=\"place-result\" hidden tabindex=\"-1\"></section>\n\
         <noscript><p>The questions need JavaScript. Without it, begin at <a href=\"{first}\">the first page</a>.</p></noscript>\n\
         </article>\n"
    );
    Ok((shell("Find your place · terakoya", "", None, "", &main), by_subject))
}

// --------------------------------------------------------------- self-check

/// Where a subject's self-check lives, below `dist/`.
fn selfcheck_href(subject: &Subject) -> String {
    format!("check-{}.html", strip_order(&subject.dir))
}

/// A subject's questions, offered at its end. Never required, never
/// recorded, and never counted: a question missed points back to its page.
/// The script (assets/js/selfcheck.js) does the looking; nothing leaves the
/// reader's browser, and nothing is kept in it either.
fn selfcheck_html(i: usize, questions: &str, subjects: &[Subject], ways: &[Way], slots: &[Slot], pages: &[Page]) -> String {
    let subject = &subjects[i];
    // Where the path goes on from here, for each brush.
    let mut next = String::new();
    for (id, _) in BRUSHES {
        let onward = slots
            .iter()
            // The same path only: another path is not "what comes next".
            .filter(|slot| slot.subject > i && subjects[slot.subject].way == subject.way && !subjects[slot.subject].side_path)
            .find_map(|slot| slot.variants.iter().copied().find(|&p| pages[p].lang.is_none_or(|l| l == id)));
        if let Some(p) = onward {
            next.push_str(&format!(" data-next-{id}=\"{}\" data-next-title-{id}=\"{}\"", pages[p].href, esc(&pages[p].front.title)));
        }
    }
    let main = format!(
        "<article class=\"page selfcheck\"{next}>\n\
         <h1>Check yourself: {name}</h1>\n\
         <p class=\"lede\">A few questions on what the pages of this subject taught. For you alone.</p>\n\
         <p>Nobody asked you to come here, and nothing depends on it. Your answers are not marked, \
         not counted and not kept: they are not written in your copybook, and no one else can see them. \
         When you leave this page they are gone.</p>\n\
         <p>If a question finds something that has slipped, you will be pointed back to the page it \
         came from. <strong>I do not know yet</strong> is always an honest answer.</p>\n\
         <div class=\"placement\">\n{questions}\
         <p><button type=\"button\" class=\"check-done\">Look them over</button></p>\n\
         <section class=\"check-result\" hidden tabindex=\"-1\"></section>\n</div>\n\
         <noscript><p>The questions need JavaScript.</p></noscript>\n\
         </article>\n",
        name = esc(&subject.title),
    );
    let crumb = crumb(subject, ways, "");
    shell(&format!("Check yourself: {} · terakoya", esc(&subject.name)), "", None, &crumb, &main)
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
    shell("Image credits · terakoya", "", None, "", &main)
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
