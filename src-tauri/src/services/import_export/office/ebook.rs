//! EPUB 3 packaging, navigation and reflowable chapter content from one approved reading order.
use super::{escape, Edition, Job, Package};
use crate::services::import_export::{Layout, Profile, Section};
use std::fmt::Write;
use time::OffsetDateTime;
use uuid::Uuid;

const CONTAINER: &str = r#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles><rootfile full-path="EPUB/book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;

/// Keep typography relative so that readers can override the font size and line spacing.
fn stylesheet(layout: &Layout) -> String {
    let indent = if layout.indent { "1.5em" } else { "0" };
    let gap = f32::from(layout.spacing) / f32::from(layout.font_size.max(1));
    let font = f32::from(layout.font_size) / 12.0;
    format!("body {{ font-family: serif; font-size: {font:.3}em; line-height: 1.5; }}\np {{ text-indent: {indent}; margin: 0 0 {gap:.3}em; white-space: pre-wrap; }}\nh1,h2,h3,h4,h5,h6 {{ break-after: avoid; }}\n")
}

/// Every spine item and the navigation document has a local title, language and stylesheet.
fn page(title: &str, language: &str, body: &str) -> String {
    let lang = escape(language);
    format!(
        r#"<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" lang="{lang}" xml:lang="{lang}">
<head><title>{}</title><link rel="stylesheet" type="text/css" href="book.css"/></head>
<body>{body}</body></html>"#,
        escape(title)
    )
}

/// Section IDs are generated from the reviewed order, never from local filenames or identifiers.
fn fragment(index: usize, section: &Section, job: &Job) -> Result<String, String> {
    let mut body = format!(r#"<div id="part{index}">"#);
    if !section.heading.is_empty() {
        write!(body, "<h1>{}</h1>", escape(&section.heading)).unwrap();
    }
    for block in &section.blocks {
        job.check()?;
        let tag = if block.heading == 0 {
            "p".to_string()
        } else {
            format!("h{}", section.heading_level(block))
        };
        write!(body, "<{tag}>").unwrap();
        for run in &block.runs {
            if run.bold {
                body.push_str("<strong>");
            }
            if run.italic {
                body.push_str("<em>");
            }
            if run.strike {
                body.push_str("<s>");
            }
            if run.code {
                body.push_str("<code>");
            }
            body.push_str(&escape(&run.text).replace('\n', "<br/>"));
            if run.code {
                body.push_str("</code>");
            }
            if run.strike {
                body.push_str("</s>");
            }
            if run.italic {
                body.push_str("</em>");
            }
            if run.bold {
                body.push_str("</strong>");
            }
        }
        write!(body, "</{tag}>").unwrap();
    }
    body.push_str("</div>");
    Ok(body)
}

/// The publication identifier is fresh, unrelated to any private project or author ID.
fn metadata(profile: &Profile) -> String {
    let now = OffsetDateTime::now_utc();
    let modified = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        now.year(),
        u8::from(now.month()),
        now.day(),
        now.hour(),
        now.minute(),
        now.second()
    );
    let mut metadata = format!(
        r#"<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
<dc:identifier id="book-id">urn:uuid:{}</dc:identifier>
<dc:title>{}</dc:title><dc:language>{}</dc:language>
<meta property="dcterms:modified">{modified}</meta>"#,
        Uuid::new_v4(),
        escape(&profile.title),
        escape(&profile.language)
    );
    for (name, text) in [("creator", &profile.byline), ("rights", &profile.rights)] {
        if !text.trim().is_empty() {
            write!(metadata, "<dc:{name}>{}</dc:{name}>", escape(text)).unwrap();
        }
    }
    metadata.push_str("</metadata>");
    metadata
}

/// Separate spine items request chapter breaks. A continuous edition uses fragment links in one item.
pub fn epub(book: &Edition, job: &Job, _warnings: &mut Vec<String>) -> Result<Vec<u8>, String> {
    job.check()?;
    let profile = &book.profile;
    if book.sections.is_empty()
        || profile.title.trim().is_empty()
        || profile.language.trim().is_empty()
    {
        return Err("An EPUB needs a title, a language and at least one section.".into());
    }
    let mut package = Package::new();
    package.write("mimetype", "application/epub+zip")?;
    package.write("META-INF/container.xml", CONTAINER)?;
    package.write("EPUB/book.css", &stylesheet(&profile.layout))?;
    let mut items = String::from(
        r#"<item id="contents" href="nav.xhtml" properties="nav" media-type="application/xhtml+xml"/>
<item id="styles" href="book.css" media-type="text/css"/>"#,
    );
    let mut spine = String::new();
    let mut nav = String::from(r#"<nav epub:type="toc"><h1>Contents</h1><ol>"#);
    let mut continuous = String::new();
    let split = profile.layout.chapter_break;
    for (index, section) in book.sections.iter().enumerate() {
        job.progress("Preparing ebook", index, book.sections.len())?;
        let label = if section.heading.trim().is_empty() {
            format!("Section {}", index + 1)
        } else {
            section.heading.clone()
        };
        let file = if split { format!("part{index}.xhtml") } else { "book.xhtml".to_owned() };
        let href = if split { file.clone() } else { format!("{file}#part{index}") };
        write!(nav, r#"<li><a href="{href}">{}</a></li>"#, escape(&label)).unwrap();
        if split || index == 0 {
            write!(
                items,
                r#"<item id="s{index}" href="{file}" media-type="application/xhtml+xml"/>"#
            )
            .unwrap();
            write!(spine, r#"<itemref idref="s{index}"/>"#).unwrap();
        }
        let body = fragment(index, section, job)?;
        if split {
            package.write(&format!("EPUB/{file}"), &page(&label, &profile.language, &body))?;
        } else {
            continuous.push_str(&body);
        }
    }
    if !split {
        package.write("EPUB/book.xhtml", &page(&profile.title, &profile.language, &continuous))?;
    }
    nav.push_str("</ol></nav>");
    package.write("EPUB/nav.xhtml", &page("Contents", &profile.language, &nav))?;
    package.write("EPUB/book.opf",&format!(r#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="book-id">{}<manifest>{items}</manifest><spine>{spine}</spine></package>"#,metadata(profile)))?;
    package.finish(job)
}
