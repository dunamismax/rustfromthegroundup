//! Book checker (`check-book`) and mdBook 0.5 preprocessor (`mdbook-preprocess`).
//!
//! Verifies slug agreement across lessons, Cargo packages, chapters and
//! `SUMMARY.md`; verifies every `{{#include}}` and captured compiler error;
//! builds the book with `mdbook build`; and checks every internal link and
//! `#fragment` anchor in the generated HTML.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

use crate::compile_fail;
use crate::exercises;
use crate::json::{self, JsonValue};
use crate::process::{normalize_newlines, run_status};
use crate::quizzes;
use crate::run::parse_lesson_number;

const SITE_URL_PREFIX: &str = "/rustfromthegroundup/";
const SKIP_HTML_PAGES: &[&str] = &["print.html", "toc.html"];

pub fn check_all(root: &Path) -> Result<(), String> {
    check_book_structure(root)?;
    compile_fail::check_captured_fresh(root)?;

    // Build the book via `mdbook build`, which invokes `cargo xtask mdbook-preprocess`.
    run_status("mdbook", &["build"], root)?;

    let book_dir = root.join("book");
    let stats = check_html_links(&book_dir, SITE_URL_PREFIX)?;
    println!(
        "check-book: OK ({} page(s), {} internal link(s) verified, {} external URL(s) skipped)",
        stats.pages, stats.internal_links, stats.external_links
    );
    Ok(())
}

pub fn check_book_structure(root: &Path) -> Result<(), String> {
    let book_toml = root.join("book.toml");
    if !book_toml.is_file() {
        return Err(format!("missing '{}'", book_toml.display()));
    }

    let src_dir = root.join("src");
    for required in ["SUMMARY.md", "index.md", "setup.md", "glossary.md"] {
        let p = src_dir.join(required);
        if !p.is_file() {
            return Err(format!("missing required book file '{}'", p.display()));
        }
    }

    // 1. Discover lesson directories and validate package names.
    let lessons_dir = root.join("lessons");
    let mut lesson_slugs = Vec::new();
    if lessons_dir.is_dir() {
        for entry in fs::read_dir(&lessons_dir)
            .map_err(|e| format!("failed to read {}: {e}", lessons_dir.display()))?
            .filter_map(Result::ok)
        {
            if entry.path().is_dir()
                && let Some(slug) = entry.file_name().to_str()
            {
                let _ = parse_lesson_number(slug)?;
                let manifest = entry.path().join("Cargo.toml");
                let text = fs::read_to_string(&manifest)
                    .map_err(|e| format!("failed to read '{}': {e}", manifest.display()))?;
                let expected_pkg = format!("name = \"l{slug}\"");
                if !text.lines().any(|l| l.trim() == expected_pkg) {
                    return Err(format!(
                        "lesson '{slug}' Cargo.toml must declare `{expected_pkg}`"
                    ));
                }
                lesson_slugs.push(slug.to_string());
            }
        }
    }
    lesson_slugs.sort();
    let lesson_set: BTreeSet<String> = lesson_slugs.iter().cloned().collect();

    // 2. Discover chapter Markdown files and check 1-to-1 bijection with lessons.
    let chapters_dir = src_dir.join("chapters");
    let mut chapter_slugs = BTreeSet::new();
    if chapters_dir.is_dir() {
        for entry in fs::read_dir(&chapters_dir)
            .map_err(|e| format!("failed to read {}: {e}", chapters_dir.display()))?
            .filter_map(Result::ok)
        {
            let p = entry.path();
            if p.is_file()
                && p.extension().and_then(|e| e.to_str()) == Some("md")
                && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
            {
                chapter_slugs.insert(stem.to_string());
            }
        }
    }

    for slug in &lesson_set {
        if !chapter_slugs.contains(slug) {
            return Err(format!(
                "lesson '{slug}' has no chapter file 'src/chapters/{slug}.md'"
            ));
        }
    }
    for slug in &chapter_slugs {
        if !lesson_set.contains(slug) {
            return Err(format!(
                "chapter 'src/chapters/{slug}.md' has no matching lesson directory 'lessons/{slug}/'"
            ));
        }
    }

    // 3. Check SUMMARY.md lists every chapter once, in numeric order, and every link exists.
    let summary_path = src_dir.join("SUMMARY.md");
    let summary_text = fs::read_to_string(&summary_path)
        .map_err(|e| format!("failed to read '{}': {e}", summary_path.display()))?;
    let summary_links = extract_markdown_link_targets(&summary_text);

    let mut summary_chapters = Vec::new();
    let mut seen_summary_chapters = BTreeSet::new();
    for target in &summary_links {
        if target.starts_with("http://") || target.starts_with("https://") {
            continue;
        }
        let target_path = src_dir.join(target);
        if !target_path.is_file() {
            return Err(format!("src/SUMMARY.md links to missing file '{target}'"));
        }
        if let Some(rest) = target.strip_prefix("chapters/")
            && let Some(slug) = rest.strip_suffix(".md")
        {
            if !seen_summary_chapters.insert(slug.to_string()) {
                return Err(format!(
                    "src/SUMMARY.md lists chapter '{slug}' more than once"
                ));
            }
            summary_chapters.push(slug.to_string());
        }
    }

    for slug in &lesson_slugs {
        if !seen_summary_chapters.contains(slug) {
            return Err(format!(
                "chapter 'chapters/{slug}.md' is missing from src/SUMMARY.md"
            ));
        }
    }
    if summary_chapters != lesson_slugs {
        return Err(format!(
            "src/SUMMARY.md chapter order ({summary_chapters:?}) does not match lesson order ({lesson_slugs:?})"
        ));
    }

    // 4. Verify all {{#include ...}} directives across every Markdown file in src/.
    let mut md_files = Vec::new();
    collect_files_with_ext(&src_dir, "md", &mut md_files)?;
    for md_file in &md_files {
        let text = normalize_newlines(
            &fs::read_to_string(md_file)
                .map_err(|e| format!("failed to read '{}': {e}", md_file.display()))?,
        );
        verify_includes_in_file(md_file, &text)?;
    }

    // 5. Per-chapter checks: compile_fail includes, quiz marker, and exercise markers.
    let cf_files = compile_fail::discover_compile_fail_files(root)?;
    for slug in &lesson_slugs {
        let chap_path = chapters_dir.join(format!("{slug}.md"));
        let chap_text = normalize_newlines(
            &fs::read_to_string(&chap_path)
                .map_err(|e| format!("failed to read '{}': {e}", chap_path.display()))?,
        );

        let quiz_marker = format!("<!-- course:quiz {slug} -->");
        if !chap_text.contains(&quiz_marker) {
            return Err(format!(
                "chapter '{}' is missing quiz marker `{quiz_marker}`",
                chap_path.display()
            ));
        }

        for cf in cf_files.iter().filter(|c| c.lesson_slug == *slug) {
            let rs_name = cf
                .path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            let txt_name = compile_fail::captured_txt_path(&cf.path);
            let txt_fname = txt_name
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            let expected_rs = format!("lessons/{slug}/compile_fail/{rs_name}");
            let expected_txt = format!("lessons/{slug}/compile_fail/{txt_fname}");
            if !chap_text.contains(&expected_rs) {
                return Err(format!(
                    "chapter '{}' does not include compiler-error source '{expected_rs}'",
                    chap_path.display()
                ));
            }
            if !chap_text.contains(&expected_txt) {
                return Err(format!(
                    "chapter '{}' does not include captured compiler output '{expected_txt}'",
                    chap_path.display()
                ));
            }
        }
    }

    Ok(())
}

fn extract_markdown_link_targets(md: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let bytes = md.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b']' && i + 1 < bytes.len() && bytes[i + 1] == b'(' {
            let start = i + 2;
            let mut end = start;
            while end < bytes.len() && bytes[end] != b')' && bytes[end] != b'\n' {
                end += 1;
            }
            if end < bytes.len() && bytes[end] == b')' {
                let target = md[start..end].trim();
                if !target.is_empty() {
                    targets.push(target.to_string());
                }
                i = end + 1;
                continue;
            }
        }
        i += 1;
    }
    targets
}

fn verify_includes_in_file(md_file: &Path, text: &str) -> Result<(), String> {
    let parent = md_file
        .parent()
        .ok_or_else(|| format!("markdown file has no parent: {}", md_file.display()))?;

    for (line_no, line) in text.lines().enumerate() {
        let mut rest = line;
        while let Some(pos) = rest.find("{{#") {
            let after = &rest[pos + 3..];
            let Some(end) = after.find("}}") else {
                break;
            };
            let directive = after[..end].trim();
            rest = &after[end + 2..];

            let arg = if let Some(a) = directive.strip_prefix("include ") {
                a.trim()
            } else if let Some(a) = directive.strip_prefix("rustdoc_include ") {
                a.trim()
            } else {
                continue;
            };

            let (rel_path, anchor) = split_include_spec(arg);
            let resolved = parent.join(rel_path);
            if !resolved.is_file() {
                return Err(format!(
                    "{}:{}: broken include `{{{{#{directive}}}}}` -> '{}' does not exist",
                    md_file.display(),
                    line_no + 1,
                    resolved.display()
                ));
            }
            if let Some(anchor_name) = anchor {
                let target_src = fs::read_to_string(&resolved)
                    .map_err(|e| format!("failed to read '{}': {e}", resolved.display()))?;
                let start_tag = format!("ANCHOR: {anchor_name}");
                let end_tag = format!("ANCHOR_END: {anchor_name}");
                if !target_src.contains(&start_tag) || !target_src.contains(&end_tag) {
                    return Err(format!(
                        "{}:{}: anchor '{anchor_name}' not found in '{}'",
                        md_file.display(),
                        line_no + 1,
                        resolved.display()
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Splits an mdBook include argument into `(file_path, optional_anchor_name)`.
/// Line ranges like `file.rs:10:20` return `anchor = None`.
fn split_include_spec(arg: &str) -> (&str, Option<&str>) {
    let mut parts = arg.split(':');
    let path = parts.next().unwrap_or(arg);
    let second = parts.next();
    let third = parts.next();
    match (second, third) {
        (Some(s), None) if !s.is_empty() && !s.bytes().all(|b| b.is_ascii_digit()) => {
            (path, Some(s))
        }
        _ => (path, None),
    }
}

fn collect_files_with_ext(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("failed to read {}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    entries.sort();

    for path in entries {
        if path.is_dir() {
            collect_files_with_ext(&path, ext, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some(ext) {
            out.push(path);
        }
    }
    Ok(())
}

// --- mdBook 0.5 Preprocessor ---

pub fn run_preprocessor(args: &[String], fallback_root: &Path) -> Result<(), String> {
    if args.first().map(String::as_str) == Some("supports") {
        let renderer = args.get(1).map(String::as_str).unwrap_or("");
        if renderer == "html" {
            return Ok(());
        }
        return Err(format!("unsupported renderer '{renderer}'"));
    }

    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .map_err(|e| format!("failed reading mdBook preprocessor stdin: {e}"))?;

    let output = preprocess_book_json(&input, fallback_root)?;
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(output.as_bytes())
        .map_err(|e| format!("failed writing mdBook preprocessor stdout: {e}"))?;
    stdout
        .flush()
        .map_err(|e| format!("failed flushing mdBook preprocessor stdout: {e}"))?;
    Ok(())
}

pub fn preprocess_book_json(input: &str, fallback_root: &Path) -> Result<String, String> {
    let mut pair = json::parse(input)?;
    let items = pair
        .as_array_mut()
        .ok_or_else(|| "mdBook preprocessor expected a 2-element JSON array".to_string())?;
    if items.len() != 2 {
        return Err(format!(
            "mdBook preprocessor expected 2 elements, got {}",
            items.len()
        ));
    }

    let book_root = items[0]
        .get("root")
        .and_then(JsonValue::as_str)
        .map_or_else(|| fallback_root.to_path_buf(), PathBuf::from);

    let mut book = items.remove(1);
    if let Some(book_items) = book.get_mut("items").and_then(JsonValue::as_array_mut) {
        for item in book_items {
            preprocess_book_item(item, &book_root)?;
        }
    }

    Ok(book.to_json_string())
}

fn preprocess_book_item(item: &mut JsonValue, root: &Path) -> Result<(), String> {
    let Some(chapter) = item.get_mut("Chapter") else {
        return Ok(());
    };
    if let Some(content_val) = chapter.get_mut("content")
        && let Some(content) = content_val.as_str()
    {
        let rendered = expand_course_markers(content, root)?;
        *content_val = JsonValue::String(rendered);
    }
    if let Some(sub_items) = chapter
        .get_mut("sub_items")
        .and_then(JsonValue::as_array_mut)
    {
        for sub in sub_items {
            preprocess_book_item(sub, root)?;
        }
    }
    Ok(())
}

fn expand_course_markers(content: &str, root: &Path) -> Result<String, String> {
    let mut out = String::with_capacity(content.len());
    for line in normalize_newlines(content).lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("<!-- course:quiz ")
            && let Some(slug) = rest.strip_suffix(" -->")
        {
            let rendered = quizzes::render_quiz_markdown(root, slug.trim())?;
            out.push_str(&rendered);
            out.push('\n');
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("<!-- course:exercise ")
            && let Some(ex_ref) = rest.strip_suffix(" -->")
        {
            let rendered = exercises::render_exercise_markdown(root, ex_ref.trim())?;
            out.push_str(&rendered);
            out.push('\n');
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    Ok(out)
}

// --- Built HTML Internal Link & Anchor Checker ---

#[derive(Debug, Default)]
pub struct LinkCheckStats {
    pub pages: usize,
    pub internal_links: usize,
    pub external_links: usize,
}

#[derive(Debug, Default)]
struct ParsedHtml {
    ids: BTreeSet<String>,
    links: Vec<(usize, String)>,
}

pub fn check_html_links(book_dir: &Path, site_url_prefix: &str) -> Result<LinkCheckStats, String> {
    let index = book_dir.join("index.html");
    if !index.is_file() {
        return Err(format!(
            "'{}' is missing: run `mdbook build` first",
            index.display()
        ));
    }

    let canon_book = book_dir
        .canonicalize()
        .unwrap_or_else(|_| book_dir.to_path_buf());

    let mut html_files = Vec::new();
    collect_files_with_ext(&canon_book, "html", &mut html_files)?;
    html_files.retain(|p| {
        p.file_name()
            .and_then(|n| n.to_str())
            .is_none_or(|name| !SKIP_HTML_PAGES.contains(&name))
    });

    let mut cache: BTreeMap<PathBuf, ParsedHtml> = BTreeMap::new();
    let mut errors = Vec::new();
    let mut external = BTreeSet::new();
    let mut checked = 0usize;

    for page in &html_files {
        let rel_page = page
            .strip_prefix(&canon_book)
            .unwrap_or(page)
            .display()
            .to_string();
        let parsed = get_parsed_html(page, &mut cache)?;
        let links = parsed.links.clone();

        for (line_no, raw) in links {
            if raw.is_empty() || raw.starts_with("//") {
                continue;
            }
            if let Some((scheme, _)) = split_scheme(&raw) {
                if scheme == "http" || scheme == "https" {
                    external.insert(raw);
                }
                continue;
            }

            checked += 1;
            let where_at = format!("{rel_page}:{line_no}: {raw}");

            // Strip query string and split fragment.
            let (before_frag, fragment) = match raw.split_once('#') {
                Some((a, b)) => (a, Some(percent_decode(b))),
                None => (raw.as_str(), None),
            };
            let path_part = before_frag.split('?').next().unwrap_or(before_frag);
            let decoded_path = percent_decode(path_part);

            let target = if decoded_path.is_empty() {
                page.clone()
            } else if decoded_path.starts_with('/') {
                let Some(rel) = decoded_path.strip_prefix(site_url_prefix) else {
                    errors.push(format!("{where_at}: root-relative link outside the book"));
                    continue;
                };
                normalize_path(&canon_book.join(rel))
            } else {
                let base = page.parent().unwrap_or(&canon_book);
                normalize_path(&base.join(&decoded_path))
            };

            let target = if target.is_dir() {
                target.join("index.html")
            } else {
                target
            };

            if !target.starts_with(&canon_book) {
                errors.push(format!("{where_at}: points outside book/"));
                continue;
            }
            if !target.is_file() {
                errors.push(format!("{where_at}: no such file"));
                continue;
            }

            if let Some(frag) = fragment
                && !frag.is_empty()
                && target.extension().and_then(|e| e.to_str()) == Some("html")
            {
                let target_parsed = get_parsed_html(&target, &mut cache)?;
                if !target_parsed.ids.contains(&frag) {
                    errors.push(format!("{where_at}: no element with id '{frag}'"));
                }
            }
        }
    }

    if !errors.is_empty() {
        return Err(format!(
            "{} broken internal link(s):\n{}",
            errors.len(),
            errors.join("\n")
        ));
    }

    Ok(LinkCheckStats {
        pages: html_files.len(),
        internal_links: checked,
        external_links: external.len(),
    })
}

fn get_parsed_html<'a>(
    path: &Path,
    cache: &'a mut BTreeMap<PathBuf, ParsedHtml>,
) -> Result<&'a ParsedHtml, String> {
    if !cache.contains_key(path) {
        let html = fs::read_to_string(path)
            .map_err(|e| format!("failed to read '{}': {e}", path.display()))?;
        cache.insert(path.to_path_buf(), parse_html_links_and_ids(&html));
    }
    cache
        .get(path)
        .ok_or_else(|| format!("missing cache entry for '{}'", path.display()))
}

fn parse_html_links_and_ids(html: &str) -> ParsedHtml {
    let mut result = ParsedHtml::default();
    let bytes = html.as_bytes();
    let mut i = 0;
    let mut line = 1usize;

    while i < bytes.len() {
        if bytes[i] == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }

        // Skip HTML comments.
        if bytes[i..].starts_with(b"<!--") {
            let end =
                find_subslice(&bytes[i + 4..], b"-->").map_or(bytes.len(), |off| i + 4 + off + 3);
            line += count_newlines(&bytes[i..end]);
            i = end;
            continue;
        }

        let tag_line = line;
        i += 1; // '<'
        if i >= bytes.len() {
            break;
        }
        if bytes[i] == b'/' || bytes[i] == b'!' || bytes[i] == b'?' {
            // Closing tag, doctype, or processing instruction: advance to '>'.
            while i < bytes.len() && bytes[i] != b'>' {
                if bytes[i] == b'\n' {
                    line += 1;
                }
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
            continue;
        }

        // Read tag name.
        let name_start = i;
        while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-') {
            i += 1;
        }
        let tag = html[name_start..i].to_ascii_lowercase();

        // Parse attributes until '>'.
        let mut id_val: Option<String> = None;
        let mut name_val: Option<String> = None;
        let mut href_val: Option<String> = None;
        let mut src_val: Option<String> = None;

        while i < bytes.len() {
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                if bytes[i] == b'\n' {
                    line += 1;
                }
                i += 1;
            }
            if i >= bytes.len() || bytes[i] == b'>' {
                if i < bytes.len() {
                    i += 1;
                }
                break;
            }
            if bytes[i] == b'/' {
                i += 1;
                continue;
            }

            let attr_start = i;
            while i < bytes.len()
                && !bytes[i].is_ascii_whitespace()
                && bytes[i] != b'='
                && bytes[i] != b'>'
                && bytes[i] != b'/'
            {
                i += 1;
            }
            let attr_name = html[attr_start..i].to_ascii_lowercase();
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                if bytes[i] == b'\n' {
                    line += 1;
                }
                i += 1;
            }

            let val = if i < bytes.len() && bytes[i] == b'=' {
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                    if bytes[i] == b'\n' {
                        line += 1;
                    }
                    i += 1;
                }
                if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                    let quote = bytes[i];
                    i += 1;
                    let v_start = i;
                    while i < bytes.len() && bytes[i] != quote {
                        if bytes[i] == b'\n' {
                            line += 1;
                        }
                        i += 1;
                    }
                    let v = decode_html_entities(&html[v_start..i]);
                    if i < bytes.len() {
                        i += 1;
                    }
                    Some(v)
                } else {
                    let v_start = i;
                    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                        i += 1;
                    }
                    Some(decode_html_entities(&html[v_start..i]))
                }
            } else {
                None
            };

            if let Some(v) = val {
                match attr_name.as_str() {
                    "id" => id_val = Some(v),
                    "name" => name_val = Some(v),
                    "href" => href_val = Some(v),
                    "src" => src_val = Some(v),
                    _ => {}
                }
            }
        }

        if let Some(id) = id_val
            && !id.is_empty()
        {
            result.ids.insert(id);
        }
        if tag == "a"
            && let Some(name) = name_val
            && !name.is_empty()
        {
            result.ids.insert(name);
        }

        match tag.as_str() {
            "a" | "link" => {
                if let Some(href) = href_val {
                    result.links.push((tag_line, href));
                }
            }
            "img" | "script" | "iframe" | "source" => {
                if let Some(src) = src_val {
                    result.links.push((tag_line, src));
                }
            }
            _ => {}
        }

        // Skip raw text inside <script> and <style> elements so JS strings
        // containing `<a href=...>` are not misparsed as HTML tags.
        if tag == "script" || tag == "style" {
            let close_tag = format!("</{tag}");
            let remaining = &html[i..];
            let lower = remaining.to_ascii_lowercase();
            if let Some(off) = lower.find(&close_tag) {
                let end = i + off;
                line += count_newlines(&bytes[i..end]);
                i = end;
            } else {
                break;
            }
        }
    }

    result
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn count_newlines(bytes: &[u8]) -> usize {
    bytes.iter().filter(|&&b| b == b'\n').count()
}

fn split_scheme(raw: &str) -> Option<(&str, &str)> {
    let (scheme, rest) = raw.split_once(':')?;
    if !scheme.is_empty()
        && scheme.as_bytes()[0].is_ascii_alphabetic()
        && scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    {
        Some((scheme, rest))
    } else {
        None
    }
}

fn decode_html_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3])
            && let Ok(val) = u8::from_str_radix(hex_str, 16)
        {
            out.push(val);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut stack = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                stack.pop();
            }
            other => stack.push(other.as_os_str()),
        }
    }
    stack
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::TempDir;

    #[test]
    fn detects_broken_include_and_slug_mismatch() {
        let tmp = TempDir::new("book-struct").expect("temp dir");
        fs::write(tmp.path().join("book.toml"), "[book]\ntitle = \"T\"\n").expect("write");
        fs::create_dir_all(tmp.path().join("src/chapters")).expect("mkdir");
        fs::create_dir_all(tmp.path().join("lessons/01-hello-world/src")).expect("mkdir");
        fs::write(
            tmp.path().join("lessons/01-hello-world/Cargo.toml"),
            "[package]\nname = \"l01-hello-world\"\nversion = \"0.1.0\"\n",
        )
        .expect("write");
        fs::write(
            tmp.path().join("lessons/01-hello-world/src/main.rs"),
            "fn main() {}\n",
        )
        .expect("write");
        fs::write(tmp.path().join("src/index.md"), "# Home\n").expect("write");
        fs::write(tmp.path().join("src/setup.md"), "# Setup\n").expect("write");
        fs::write(tmp.path().join("src/glossary.md"), "# Glossary\n").expect("write");
        fs::write(
            tmp.path().join("src/SUMMARY.md"),
            "# Summary\n- [Home](index.md)\n- [Lesson 1](chapters/01-hello-world.md)\n",
        )
        .expect("write");

        // Good chapter passes.
        fs::write(
            tmp.path().join("src/chapters/01-hello-world.md"),
            "# Lesson 1\n{{#include ../../lessons/01-hello-world/src/main.rs}}\n<!-- course:quiz 01-hello-world -->\n",
        )
        .expect("write");
        check_book_structure(tmp.path()).expect("valid structure passes");

        // Broken include fails.
        fs::write(
            tmp.path().join("src/chapters/01-hello-world.md"),
            "# Lesson 1\n{{#include ../../lessons/01-hello-world/src/missing.rs}}\n<!-- course:quiz 01-hello-world -->\n",
        )
        .expect("write");
        let err = check_book_structure(tmp.path()).expect_err("broken include must fail");
        assert!(err.contains("broken include"), "unexpected error: {err}");

        // Restore chapter, then break SUMMARY.md.
        fs::write(
            tmp.path().join("src/chapters/01-hello-world.md"),
            "# Lesson 1\n{{#include ../../lessons/01-hello-world/src/main.rs}}\n<!-- course:quiz 01-hello-world -->\n",
        )
        .expect("write");
        fs::write(
            tmp.path().join("src/SUMMARY.md"),
            "# Summary\n- [Home](index.md)\n",
        )
        .expect("write");
        let err = check_book_structure(tmp.path()).expect_err("missing summary entry must fail");
        assert!(
            err.contains("missing from src/SUMMARY.md"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn checks_html_internal_links_and_anchors() {
        let tmp = TempDir::new("book-html").expect("temp dir");
        fs::write(
            tmp.path().join("index.html"),
            r#"<!doctype html><html><body>
            <h1 id="top">Home</h1>
            <a href="other.html#sec">ok</a>
            <a href="https://example.com/external">ext</a>
            </body></html>"#,
        )
        .expect("write");
        fs::write(
            tmp.path().join("other.html"),
            r#"<!doctype html><html><body><h2 id="sec">Section</h2></body></html>"#,
        )
        .expect("write");

        let stats =
            check_html_links(tmp.path(), "/rustfromthegroundup/").expect("valid links pass");
        assert_eq!(stats.pages, 2);
        assert_eq!(stats.internal_links, 1);
        assert_eq!(stats.external_links, 1);

        // Broken anchor fails.
        fs::write(
            tmp.path().join("index.html"),
            r#"<a href="other.html#nope">bad anchor</a>"#,
        )
        .expect("write");
        let err = check_html_links(tmp.path(), "/rustfromthegroundup/")
            .expect_err("missing anchor must fail");
        assert!(
            err.contains("no element with id 'nope'"),
            "unexpected error: {err}"
        );

        // Missing file fails.
        fs::write(
            tmp.path().join("index.html"),
            r#"<a href="missing.html">bad</a>"#,
        )
        .expect("write");
        let err = check_html_links(tmp.path(), "/rustfromthegroundup/")
            .expect_err("missing target file must fail");
        assert!(err.contains("no such file"), "unexpected error: {err}");
    }

    #[test]
    fn preprocessor_expands_quiz_and_exercise_markers() {
        let tmp = TempDir::new("book-preproc").expect("temp dir");
        fs::create_dir_all(tmp.path().join("quizzes/01-hello-world")).expect("mkdir");
        fs::write(
            tmp.path().join("quizzes/01-hello-world/q1.rs"),
            "fn main() { println!(\"Hi\"); }\n",
        )
        .expect("write");
        fs::write(
            tmp.path().join("quizzes/01-hello-world.toml"),
            r#"lesson = "01-hello-world"
[[question]]
id = "q1"
prompt = "What does this print?"
snippet = "q1.rs"
kind = "output"
answer = "Hi\n"
options = ["Hi", "Bye"]
correct_option = 0
explanation = "It prints Hi."
"#,
        )
        .expect("write");
        fs::create_dir_all(tmp.path().join("solutions/01-hello-world")).expect("mkdir");
        fs::write(
            tmp.path().join("solutions/01-hello-world/1-greet.rs"),
            "pub fn greet() -> &'static str { \"Hi\" }\n",
        )
        .expect("write");

        let root_json =
            JsonValue::String(tmp.path().to_string_lossy().into_owned()).to_json_string();
        let input = format!(
            r###"[{{"root":{root_json}}},{{"items":[{{"Chapter":{{"name":"L1","content":"## Check\n<!-- course:quiz 01-hello-world -->\n<!-- course:exercise 01-hello-world/1-greet -->\n","sub_items":[]}}}}]}}]"###
        );
        let out = preprocess_book_json(&input, tmp.path()).expect("preprocess");
        let parsed = json::parse(&out).expect("valid JSON output");
        let content = parsed
            .get("items")
            .and_then(JsonValue::as_array)
            .and_then(|arr| arr.first())
            .and_then(|item| item.get("Chapter"))
            .and_then(|ch| ch.get("content"))
            .and_then(JsonValue::as_str)
            .expect("chapter content");
        assert!(content.contains("Question 1: What does this print?"));
        assert!(content.contains("cargo test -p x01-1-greet"));
        assert!(content.contains("Worked solution"));
    }
}
