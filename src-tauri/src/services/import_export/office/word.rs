//! Build a self-contained, editable WordprocessingML document with named paragraph styles.
use super::{escape, Edition, Job, Package};
use crate::services::import_export::{Layout, Profile, Run};
use std::fmt::Write;

const WORD: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const TYPES: &str = r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
<Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
<Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
</Types>"#;
const ROOT: &str = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
</Relationships>"#;
const RELATIONS: &str = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>"#;

/// Only approved public fields may appear in the office document's properties.
fn properties(profile: &Profile) -> String {
    format!(
        r#"<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/">
<dc:title>{}</dc:title><dc:creator>{}</dc:creator><dc:language>{}</dc:language>
</cp:coreProperties>"#,
        escape(&profile.title),
        escape(&profile.byline),
        escape(&profile.language)
    )
}

/// Paragraph measures use twentieths of a point, while font sizes use half points.
fn styles(profile: &Profile) -> String {
    let layout = &profile.layout;
    let body = u16::from(layout.font_size) * 2;
    let after = u16::from(layout.spacing) * 20;
    let indent = if layout.indent { 360 } else { 0 };
    let mut xml = format!(
        r#"<w:styles xmlns:w="{WORD}">
<w:style w:type="paragraph" w:default="1" w:styleId="Normal">
<w:name w:val="Normal"/><w:qFormat/>
<w:pPr><w:spacing w:after="{after}"/><w:ind w:firstLine="{indent}"/></w:pPr>
<w:rPr><w:sz w:val="{body}"/><w:lang w:val="{}"/></w:rPr></w:style>"#,
        escape(&profile.language)
    );
    for level in 0..=6u16 {
        let (id, name, size, outline) = if level == 0 {
            ("Title".to_string(), "Title".to_string(), body + 20, String::new())
        } else {
            (
                format!("Heading{level}"),
                format!("heading {level}"),
                body + 14 - 2 * level,
                format!(r#"<w:outlineLvl w:val="{}"/>"#, level - 1),
            )
        };
        write!(xml,r#"<w:style w:type="paragraph" w:styleId="{id}">
<w:name w:val="{name}"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/>
<w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before="240" w:after="160"/><w:ind w:firstLine="0"/>{outline}</w:pPr>
<w:rPr><w:b/><w:sz w:val="{size}"/></w:rPr></w:style>"#).unwrap();
    }
    xml.push_str("</w:styles>");
    xml
}

/// A line break or tab is a run child in Word, not whitespace inside a text node.
fn write_run(xml: &mut String, run: &Run) {
    xml.push_str("<w:r>");
    if run.bold || run.italic || run.code || run.strike {
        xml.push_str("<w:rPr>");
        if run.code {
            xml.push_str(r#"<w:rFonts w:ascii="Consolas" w:hAnsi="Consolas"/>"#);
        }
        if run.bold {
            xml.push_str("<w:b/>");
        }
        if run.italic {
            xml.push_str("<w:i/>");
        }
        if run.strike {
            xml.push_str("<w:strike/>");
        }
        xml.push_str("</w:rPr>");
    }
    for part in run.text.split_inclusive(['\n', '\t']) {
        let text = part.strip_suffix(['\n', '\t']).unwrap_or(part);
        if !text.is_empty() {
            write!(xml, r#"<w:t xml:space="preserve">{}</w:t>"#, escape(text)).unwrap();
        }
        if part.ends_with('\n') {
            xml.push_str("<w:br/>");
        }
        if part.ends_with('\t') {
            xml.push_str("<w:tab/>");
        }
    }
    xml.push_str("</w:r>");
}

/// Page breaks belong to the first visible paragraph, even when chapter headings are hidden.
fn paragraph(xml: &mut String, style: &str, runs: &[Run], page: bool) {
    write!(xml, r#"<w:p><w:pPr><w:pStyle w:val="{style}"/>"#).unwrap();
    if page {
        xml.push_str("<w:pageBreakBefore/>");
    }
    xml.push_str("</w:pPr>");
    for run in runs {
        write_run(xml, run);
    }
    xml.push_str("</w:p>");
}

/// Word page geometry is stored in twips. The default book trim is six by nine inches.
fn page_settings(layout: &Layout) -> String {
    let (width, height) = match layout.page_size.as_str() {
        "a4" => (11906, 16838),
        "letter" => (12240, 15840),
        _ => (8640, 12960),
    };
    format!(
        r#"<w:sectPr><w:pgSz w:w="{width}" w:h="{height}"/><w:pgMar w:top="1080" w:right="1080" w:bottom="1080" w:left="1080" w:header="540" w:footer="540" w:gutter="0"/></w:sectPr>"#
    )
}

/// Build a DOCX from reviewed sections without interpreting prose as links, fields or markup.
pub fn docx(book: &Edition, job: &Job, _warnings: &mut Vec<String>) -> Result<Vec<u8>, String> {
    job.check()?;
    let mut package = Package::new();
    package.write("[Content_Types].xml", TYPES)?;
    package.write("_rels/.rels", ROOT)?;
    package.write("docProps/core.xml", &properties(&book.profile))?;
    package.write("word/_rels/document.xml.rels", RELATIONS)?;
    package.write("word/styles.xml", &styles(&book.profile))?;
    let mut xml = format!(r#"<w:document xmlns:w="{WORD}"><w:body>"#);
    for (index, section) in book.sections.iter().enumerate() {
        job.progress("Preparing Word document", index, book.sections.len())?;
        let mut page = index != 0 && book.profile.layout.chapter_break;
        if !section.heading.is_empty() {
            let title = Run { text: section.heading.clone(), ..Run::default() };
            paragraph(&mut xml, if index == 0 { "Title" } else { "Heading1" }, &[title], page);
            page = false;
        }
        for block in &section.blocks {
            job.check()?;
            let style = if block.heading == 0 {
                "Normal".to_string()
            } else {
                format!("Heading{}", section.heading_level(block))
            };
            paragraph(&mut xml, &style, &block.runs, page);
            page = false;
        }
    }
    xml.push_str(&page_settings(&book.profile.layout));
    xml.push_str("</w:body></w:document>");
    package.write("word/document.xml", &xml)?;
    package.finish(job)
}
