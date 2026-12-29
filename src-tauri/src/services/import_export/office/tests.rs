//! Inspect the generated packages and test the reader against independent WordprocessingML.
use super::*;
use crate::services::import_export::{Block, Layout, Profile, Run, Section};
use roxmltree::Document;
use std::io::{Cursor, Read, Write};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

/// A non-alphabetical edition catches filename-based ordering and exercises XML escaping.
fn sample() -> Edition {
    Edition {
        profile: Profile {
            title: "Earth & <Sky>".into(),
            byline: "Ana 李".into(),
            rights: "© Ana".into(),
            language: "en-GB".into(),
            layout: Layout { indent: true, spacing: 7, ..Layout::default() },
            ..Profile::default()
        },
        sections: vec![
            Section { heading: "Earth & <Sky>".into(), blocks: vec![] },
            Section {
                heading: "Zulu".into(),
                blocks: vec![
                    Block {
                        heading: 2,
                        runs: vec![Run { text: "The bell".into(), ..Run::default() }],
                    },
                    Block {
                        heading: 0,
                        runs: vec![
                            Run { text: "Do ".into(), ..Run::default() },
                            Run {
                                text: "listen".into(),
                                bold: true,
                                italic: true,
                                ..Run::default()
                            },
                            Run { text: "  here\nNow\t& <later> 🌅".into(), ..Run::default() },
                        ],
                    },
                ],
            },
            Section { heading: "Alpha".into(), blocks: vec![] },
            Section {
                heading: String::new(),
                blocks: vec![Block {
                    heading: 0,
                    runs: vec![Run { text: "Untitled prose".into(), ..Run::default() }],
                }],
            },
        ],
    }
}

/// Read one member independently of the production package reader.
fn part(bytes: &[u8], name: &str) -> String {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut member = zip.by_name(name).unwrap();
    let mut xml = String::new();
    member.read_to_string(&mut xml).unwrap();
    xml
}

/// Ensure every XML member is well formed, including metadata and relationships.
fn parse_parts(bytes: &[u8]) {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    for index in 0..zip.len() {
        let mut member = zip.by_index(index).unwrap();
        if member.name() != "mimetype" && !member.name().ends_with(".css") {
            let mut xml = String::new();
            member.read_to_string(&mut xml).unwrap();
            Document::parse(&xml).unwrap();
        }
    }
}

/// Named styles and page controls must survive independent inspection and a second intake.
#[test]
fn word_styles_breaks_and_text_agree_with_review() {
    let mut warnings = Vec::new();
    let bytes = docx(&sample(), &Job::default(), &mut warnings).unwrap();
    parse_parts(&bytes);
    let xml = part(&bytes, "word/document.xml");
    assert_eq!(xml.matches("<w:pageBreakBefore").count(), 3);
    assert!(xml.contains("Heading1") && xml.contains("Heading3"));
    assert!(xml.contains("<w:b/>") && xml.contains("<w:i/>"));
    let styles = part(&bytes, "word/styles.xml");
    assert!(styles.contains("Heading1") && styles.contains("w:after=\"140\""));
    assert!(part(&bytes, "docProps/core.xml").contains("Ana 李"));
    let markdown = read_docx(&bytes, &mut warnings).unwrap();
    assert!(markdown.contains("# Earth & <Sky>"));
    assert!(markdown.contains("# Zulu\n\n### The bell"));
    assert!(markdown.contains("Do ***listen***  here\nNow\t& <later> 🌅"));
    assert!(markdown.ends_with("# Alpha\n\nUntitled prose"));
}

/// Follow navigation links to the exact ordered spine and inspect the uncompressed OCF marker.
#[test]
fn epub_is_navigable_and_honors_hidden_titles() {
    let bytes = epub(&sample(), &Job::default(), &mut Vec::new()).unwrap();
    parse_parts(&bytes);
    let mut zip = ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let first = zip.by_index(0).unwrap();
    assert_eq!(first.name(), "mimetype");
    assert_eq!(first.compression(), CompressionMethod::Stored);
    assert_eq!(&bytes[28..30], &[0, 0]);
    assert_eq!(part(&bytes, "mimetype"), "application/epub+zip");
    let xml = part(&bytes, "EPUB/book.opf");
    let opf = Document::parse(&xml).unwrap();
    let entries: Vec<_> = opf
        .descendants()
        .filter(|n| n.tag_name().name() == "itemref")
        .map(|n| {
            let id = n.attribute("idref").unwrap();
            opf.descendants()
                .find(|x| x.attribute("id") == Some(id))
                .unwrap()
                .attribute("href")
                .unwrap()
        })
        .collect();
    let nav_xml = part(&bytes, "EPUB/nav.xhtml");
    let nav = Document::parse(&nav_xml).unwrap();
    let links: Vec<_> = nav.descendants().filter(|n| n.tag_name().name() == "a").collect();
    assert_eq!(links.len(), 4);
    assert_eq!(links.iter().map(|n| n.attribute("href").unwrap()).collect::<Vec<_>>(), entries);
    assert_eq!(links[0].text(), Some("Earth & <Sky>"));
    assert_eq!(links[1].text(), Some("Zulu"));
    assert_eq!(links[2].text(), Some("Alpha"));
    assert!(xml.contains("Ana 李") && xml.contains("en-GB") && xml.contains("© Ana"));
    let chapter = part(&bytes, &format!("EPUB/{}", entries[1]));
    assert!(chapter.contains("<strong><em>listen</em></strong>"));
    assert!(chapter.contains("&lt;later&gt; 🌅"));
    let untitled = part(&bytes, &format!("EPUB/{}", entries[3]));
    assert!(untitled.contains("Untitled prose") && !untitled.contains("<h1>"));
}

/// Continuous books keep every navigation target while using just one spine item.
#[test]
fn continuous_epub_navigation_targets_the_reviewed_sections() {
    let mut book = sample();
    book.profile.layout.chapter_break = false;
    let bytes = epub(&book, &Job::default(), &mut vec![]).unwrap();
    parse_parts(&bytes);
    assert_eq!(part(&bytes, "EPUB/book.opf").matches("<itemref ").count(), 1);
    let nav = part(&bytes, "EPUB/nav.xhtml");
    let body = part(&bytes, "EPUB/book.xhtml");
    for i in 0..book.sections.len() {
        assert!(nav.contains(&format!("book.xhtml#part{i}\"")));
        assert_eq!(body.matches(&format!("id=\"part{i}\"")).count(), 1);
    }
    assert!(body.find("Zulu").unwrap() < body.find("Alpha").unwrap());
}

/// Simulate third-party content with an unrelated namespace prefix and non-body parts.
fn foreign(body: &str, extras: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let xml = format!(
        r#"<m:document xmlns:m="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><m:body>{body}</m:body></m:document>"#
    );
    for (name, content) in [
        ("[Content_Types].xml",r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#),
        ("_rels/.rels",r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#),
        ("word/document.xml",xml.as_str()),
    ].into_iter().chain(extras.iter().copied()) {
        zip.start_file(name,SimpleFileOptions::default()).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// Visibility and review matter more than retaining unsupported XML during conversion.
#[test]
fn import_reports_unsupported_material_without_inserting_private_text() {
    let bytes = foreign(
        r#"<m:p><m:pPr><m:pStyle m:val="Heading1"/></m:pPr><m:r><m:t>A</m:t></m:r></m:p>
        <m:p><m:ins><m:r><m:t>Present</m:t></m:r></m:ins>
        <m:del><m:r><m:delText>Deleted</m:delText></m:r></m:del>
        <m:r><m:rPr><m:vanish/></m:rPr><m:t>Hidden</m:t></m:r>
        <m:hyperlink><m:r><m:rPr><m:i/><m:b m:val="false"/></m:rPr><m:t>link</m:t></m:r></m:hyperlink>
        <m:r><m:drawing/></m:r></m:p><m:tbl><m:tr><m:tc><m:p><m:r><m:t>Table</m:t></m:r></m:p></m:tc></m:tr></m:tbl>"#,
        &[("word/comments.xml", "<comments/>"), ("word/footnotes.xml", "<footnotes/>")],
    );
    let mut warnings = vec![];
    let result = read_docx(&bytes, &mut warnings).unwrap();
    assert_eq!(result, "# A\n\nPresent*link*\n\n| Table |");
    let messages = warnings.join(" ").to_lowercase();
    for loss in ["comment", "footnote", "hidden", "tracked", "table", "image", "link"] {
        assert!(messages.contains(loss), "{loss} missing in {messages}");
    }
}

/// Keep cell boundaries, literal separators and Unicode without synthesizing headings that
/// would split the manuscript. Statements on either side keep their original order.
#[test]
fn tables_preserve_rows_blank_cells_and_emphasis_without_chapter_markers() {
    let bytes = foreign(
        r#"<m:p><m:r><m:t>Before</m:t></m:r></m:p>
        <m:tbl><m:tblPr/><m:tblGrid/><m:tr>
          <m:tc><m:p><m:pPr><m:pStyle m:val="Heading1"/></m:pPr>
            <m:r><m:t>Chapter 7</m:t><m:br/><m:t># Date</m:t></m:r></m:p></m:tc>
          <m:tc><m:p/></m:tc>
          <m:tc><m:p><m:r><m:rPr><m:b/></m:rPr><m:t>Été</m:t></m:r></m:p>
            <m:p><m:r><m:t>A|B</m:t></m:r></m:p></m:tc>
        </m:tr><m:tr>
          <m:tc><m:p><m:r><m:t>Next</m:t></m:r></m:p></m:tc>
          <m:tc><m:p><m:r><m:t>船</m:t></m:r></m:p></m:tc>
          <m:tc><m:p/></m:tc>
        </m:tr></m:tbl>
        <m:p><m:r><m:t>After</m:t></m:r></m:p>"#,
        &[],
    );
    let mut warnings = vec![];
    assert_eq!(
        read_docx(&bytes, &mut warnings).unwrap(),
        "Before\n\n| Chapter 7 # Date |  | **Été** / A\\|B |\n| Next | 船 |  |\n\nAfter"
    );
    assert!(warnings.iter().any(|w| w.contains("Table headings")));
}

/// A row deletion is stored in row properties, outside its paragraphs. Similarly,
/// a merged continuation or nested drawing must not leak older text into a visible row.
#[test]
fn table_only_documents_exclude_private_and_superseded_cells() {
    let bytes = foreign(
        r#"<m:tbl>
          <m:tr><m:trPr><m:del/></m:trPr><m:tc><m:p><m:r><m:t>Deleted row</m:t></m:r></m:p></m:tc></m:tr>
          <m:tr>
            <m:tc><m:tcPr><m:cellDel/></m:tcPr><m:p><m:r><m:t>Removed</m:t></m:r></m:p></m:tc>
            <m:tc><m:tcPr><m:gridSpan m:val="999999999"/></m:tcPr>
              <m:p><m:ins><m:r><m:t>Visible</m:t></m:r></m:ins>
                <m:moveFrom><m:r><m:t>Moved</m:t></m:r></m:moveFrom>
                <m:del><m:r><m:t>Deleted</m:t></m:r></m:del>
                <m:r><m:rPr><m:vanish/></m:rPr><m:t>Hidden</m:t></m:r>
                <m:r><m:drawing><m:t>Object</m:t></m:drawing></m:r>
                <m:r><m:instrText>Private field</m:instrText></m:r>
              </m:p>
              <m:tbl><m:tr><m:tc><m:p><m:r><m:t>Nested</m:t></m:r></m:p></m:tc></m:tr></m:tbl>
            </m:tc>
            <m:tc><m:tcPr><m:vMerge/></m:tcPr><m:p><m:r><m:t>Old</m:t></m:r></m:p></m:tc>
          </m:tr>
        </m:tbl>"#,
        &[("word/comments.xml", "<comments>Private note</comments>")],
    );
    let mut warnings = vec![];
    assert_eq!(read_docx(&bytes, &mut warnings).unwrap(), "| Visible |  |");
    let messages = warnings.join(" ").to_lowercase();
    for loss in ["tracked", "hidden", "merged", "nested", "images", "comments", "fields"] {
        assert!(messages.contains(loss), "{loss} missing in {messages}");
    }
}

/// A hidden-only table must still fail the visible-text check, even with multiple cells.
#[test]
fn blank_table_delimiters_cannot_be_imported_as_writing() {
    let bytes = foreign(
        r#"<m:tbl><m:tr><m:tc><m:p><m:r><m:rPr><m:webHidden/></m:rPr>
        <m:t>Private</m:t></m:r></m:p></m:tc><m:tc><m:p/></m:tc></m:tr></m:tbl>"#,
        &[],
    );
    assert!(read_docx(&bytes, &mut vec![]).unwrap_err().contains("no supported"));
}

/// Word can split a single emphasized word into several runs at a bookmark or proofing mark.
#[test]
fn adjacent_runs_keep_a_single_emphasis_span() {
    let bytes = foreign(
        r#"<m:p>
          <m:r><m:rPr><m:i/></m:rPr><m:t>  Sea</m:t></m:r>
          <m:proofErr m:type="spellStart"/>
          <m:r><m:rPr><m:i/></m:rPr><m:t>side  </m:t></m:r>
          <m:r><m:t>story</m:t></m:r>
        </m:p>"#,
        &[],
    );
    assert_eq!(read_docx(&bytes, &mut vec![]).unwrap(), "  *Seaside*  story");
}

/// Invalid and oversized archive members must never be interpreted as valid empty writing.
#[test]
fn unsafe_or_damaged_word_packages_are_rejected() {
    let mut warnings = vec![];
    let valid_body = "<m:p><m:r><m:t>Visible</m:t></m:r></m:p>";
    assert_eq!(read_docx(&foreign(valid_body, &[]), &mut warnings).unwrap(), "Visible");
    for bytes in [
        vec![1, 2, 3],
        foreign("<m:p>", &[]),
        foreign(valid_body, &[("../outside", "")]),
        foreign(valid_body, &[("word/vbaProject.bin", "")]),
    ] {
        assert!(read_docx(&bytes, &mut warnings).is_err());
    }
    let massive = "a".repeat(16 * 1024 * 1024 + 1);
    let too_large = foreign(&format!("<m:p><m:r><m:t>{massive}</m:t></m:r></m:p>"), &[]);
    assert!(read_docx(&too_large, &mut warnings).unwrap_err().contains("limit"));
}

/// Rendering must stop promptly and reject unrepresentable XML without mutating a source.
#[test]
fn invalid_control_and_cancelled_job_do_not_create_artifacts() {
    let job = Job::default();
    let mut book = sample();
    book.sections[1].heading.push('\0');
    for render in [docx, epub] {
        assert!(render(&book, &job, &mut Vec::new()).is_err());
    }
    job.stopped.store(true, std::sync::atomic::Ordering::Release);
    assert!(docx(&sample(), &job, &mut Vec::new()).is_err());
    assert!(epub(&sample(), &job, &mut Vec::new()).is_err());
}
