//! Lay out approved prose as selectable, embedded-font PDF pages without system font dependencies.
use super::{Edition, Job, Layout, Run};
use krilla::{
    geom::Point,
    metadata::Metadata,
    page::PageSettings,
    text::{Font, GlyphId, KrillaGlyph, TextDirection},
    Document,
};
use rustybuzz::{Direction, Face, UnicodeBuffer};

/// All positions, including the 3/4 inch body margins, are in PDF points.
const MARGIN: f32 = 54.;
/// Limit the number of pages retained by the PDF serializer for a single review.
const MAX_PAGES: usize = 5000;

/// Keep the layout and embedding engines on exactly the same bundled face.
struct Typeface {
    pdf: Font,
    metrics: Face<'static>,
}

/// These four positions are pinned by the typst-assets version. Check the family at runtime
/// so an upstream reorder cannot silently change an author's page layout.
fn typefaces() -> Result<Vec<Typeface>, String> {
    let mut assets = typst_assets::fonts();
    ["Regular", "Bold", "Italic", "BoldItalic"]
        .iter()
        .map(|style| {
            let unavailable = "The bundled Libertinus Serif font could not be loaded.";
            let data = assets.next().ok_or(unavailable)?;
            let metrics = Face::from_slice(data, 0).ok_or(unavailable)?;
            let expected = format!("LibertinusSerif-{style}");
            if !metrics.names().into_iter().any(|name| {
                name.name_id == ttf_parser::name_id::POST_SCRIPT_NAME
                    && name.to_string().as_deref() == Some(&expected)
            }) {
                return Err(unavailable.into());
            }
            Ok(Typeface { pdf: Font::new(data.into(), 0).ok_or(unavailable)?, metrics })
        })
        .collect()
}

/// Only the current page's shaped runs remain in the layout buffer. Each glyph carries
/// its original UTF-8 span, so ligatures and combining characters stay selectable.
struct Fragment {
    origin: Point,
    style: usize,
    size: f32,
    text: String,
    glyphs: Vec<KrillaGlyph>,
}

/// Accumulate the current line position and flush complete pages to the same PDF document.
struct Typesetter<'a> {
    job: &'a Job,
    document: Document,
    layout: &'a Layout,
    fonts: Vec<Typeface>,
    running_title: String,
    width: f32,
    height: f32,
    page: usize,
    fragments: Vec<Fragment>,
    x: f32,
    y: f32,
}

/// Explain the limitation before publication instead of replacing a character in the final book.
fn unsupported(ch: char) -> String {
    format!("Libertinus Serif cannot typeset U+{:04X} in this PDF. Use DOCX or EPUB to keep the original text.", ch as u32)
}

impl Typesetter<'_> {
    /// Draw the current page only when it contains prose, even at adjoining chapter breaks.
    fn finish_page(&mut self) -> Result<(), String> {
        self.job.check()?;
        if !self.fragments.is_empty() {
            if self.page >= MAX_PAGES {
                return Err(format!("PDF exceeds {MAX_PAGES} pages. Select fewer chapters."));
            }
            self.page += 1;
            let settings =
                PageSettings::from_wh(self.width, self.height).ok_or("Invalid PDF page size.")?;
            let mut page = self.document.start_page_with(settings);
            let mut surface = page.surface();
            if self.layout.header {
                let regular = &self.fonts[0].pdf;
                if !self.running_title.is_empty() {
                    surface.draw_text(
                        Point::from_xy(MARGIN, 31.),
                        regular.clone(),
                        9.,
                        &self.running_title,
                        false,
                        TextDirection::LeftToRight,
                    );
                }
                surface.draw_text(
                    Point::from_xy(self.width - MARGIN - 23., 31.),
                    regular.clone(),
                    9.,
                    &self.page.to_string(),
                    false,
                    TextDirection::LeftToRight,
                );
            }
            for piece in self.fragments.drain(..) {
                surface.draw_glyphs(
                    piece.origin,
                    &piece.glyphs,
                    self.fonts[piece.style].pdf.clone(),
                    &piece.text,
                    piece.size,
                    false,
                );
            }
            surface.finish();
            page.finish();
        }
        self.x = MARGIN;
        self.y = MARGIN;
        Ok(())
    }

    /// Top-down baselines include extra leading for descenders and accents.
    fn next_line(&mut self, size: f32) {
        self.x = MARGIN;
        self.y += size * 1.4;
    }

    /// Split at ordinary spaces whenever possible. Very long words wrap at cluster
    /// boundaries, never inside a UTF-8 code point or a shaped ligature.
    fn draw_chunk(&mut self, text: &str, style: usize, size: f32) -> Result<(), String> {
        self.job.check()?;
        let mut input = UnicodeBuffer::new();
        input.push_str(text);
        input.guess_segment_properties();
        if input.direction() == Direction::RightToLeft
            || text.chars().any(|ch| matches!(ch, '\u{0590}'..='\u{08FF}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'))
        {
            return Err("PDF layout currently supports left-to-right writing. Use DOCX or EPUB for bidirectional text.".into());
        }
        input.set_direction(Direction::LeftToRight);
        let face = &self.fonts[style].metrics;
        let em = face.units_per_em() as f32;
        let output = rustybuzz::shape(face, &[], input);
        let info = output.glyph_infos();
        let positions = output.glyph_positions();
        let offset = |i: usize| info.get(i).map_or(text.len(), |glyph| glyph.cluster as usize);
        let mut start = 0;
        while start < info.len() {
            if self.y + 1.35 * size > self.height - MARGIN {
                self.finish_page()?;
            }
            let remaining = self.width - MARGIN - self.x;
            let mut end = start;
            let mut advance = 0.;
            let mut last_space = None;
            while end < info.len() {
                let mut next = end + 1;
                while next < info.len() && offset(next) == offset(end) {
                    next += 1;
                }
                if info[end..next].iter().any(|glyph| glyph.glyph_id == 0) {
                    let source = &text[offset(end)..offset(next)];
                    let ch = source
                        .chars()
                        .find(|&ch| self.fonts[style].metrics.glyph_index(ch).is_none())
                        .or_else(|| source.chars().next())
                        .unwrap_or('\u{FFFD}');
                    return Err(unsupported(ch));
                }
                let width = positions[end..next].iter().map(|p| p.x_advance as f32).sum::<f32>()
                    * size
                    / em;
                if advance + width > remaining {
                    break;
                }
                advance += width;
                if text[offset(end)..offset(next)].ends_with(' ') {
                    last_space = Some((next, advance));
                }
                end = next;
            }
            if end < info.len() {
                if let Some((cut, width)) = last_space {
                    end = cut;
                    advance = width;
                } else if self.fragments.last().is_some_and(|piece| piece.origin.y == self.y + size)
                {
                    // A preceding emphasis run may have used up the remaining line width.
                    // First-line indentation alone should never force a blank line.
                    self.next_line(size);
                    continue;
                } else if start == end {
                    return Err(
                        "This character is wider than a page. Reduce the PDF font size.".into()
                    );
                }
            }

            let mut glyphs = Vec::with_capacity(end - start);
            let mut at = start;
            while at < end {
                let mut next = at + 1;
                while next < end && offset(next) == offset(at) {
                    next += 1;
                }
                let span = offset(at) - offset(start)..offset(next) - offset(start);
                for i in at..next {
                    let p = positions[i];
                    glyphs.push(KrillaGlyph::new(
                        GlyphId::new(info[i].glyph_id),
                        p.x_advance as f32 / em,
                        p.x_offset as f32 / em,
                        p.y_offset as f32 / em,
                        p.y_advance as f32 / em,
                        span.clone(),
                        None,
                    ));
                }
                at = next;
            }
            self.fragments.push(Fragment {
                origin: Point::from_xy(self.x, self.y + size),
                style,
                size,
                glyphs,
                text: text[offset(start)..offset(end)].to_owned(),
            });
            self.x += advance;
            if end < info.len() {
                self.next_line(size);
            }
            start = end;
        }
        Ok(())
    }

    /// Keep line breaks between and within emphasis runs. Avoid shaping an entire book
    /// at once when an imported chapter contains one exceptionally long paragraph.
    fn paragraph(&mut self, runs: &[Run], heading: bool, size: f32) -> Result<(), String> {
        if self.y + 1.35 * size > self.height - MARGIN {
            self.finish_page()?;
        }
        if self.layout.indent && !heading {
            self.x += size * 1.5;
        }
        for run in runs {
            let style = usize::from(heading || run.bold) + 2 * usize::from(run.italic);
            for (index, line) in run.text.split('\n').enumerate() {
                if index > 0 {
                    self.next_line(size);
                }
                let expanded;
                let mut rest = if line.contains('\t') {
                    expanded = line.replace('\t', "    ");
                    expanded.as_str()
                } else {
                    line
                };
                while !rest.is_empty() {
                    let mut end = rest.len().min(8192);
                    if end < rest.len() {
                        while !rest.is_char_boundary(end) {
                            end -= 1;
                        }
                        if let Some(split) = rest[..end].rfind(' ').filter(|&i| i > end / 2) {
                            end = split + 1;
                        }
                    }
                    self.draw_chunk(&rest[..end], style, size)?;
                    rest = &rest[end..];
                }
            }
        }
        self.next_line(size);
        self.y += self.layout.spacing as f32;
        Ok(())
    }
}

/// Compose the running title within a fixed width, reserving space for the page number.
fn running_title(title: &str, face: &Face<'_>, available: f32) -> Result<String, String> {
    let mut line = String::new();
    let mut width = 0.;
    for ch in title.chars() {
        let ch = if ch.is_whitespace() { ' ' } else { ch };
        let advance = face
            .glyph_index(ch)
            .and_then(|id| face.glyph_hor_advance(id))
            .ok_or_else(|| unsupported(ch))?;
        width += advance as f32 * 9. / face.units_per_em() as f32;
        if width > available {
            line.push('…');
            break;
        }
        line.push(ch);
    }
    Ok(line)
}

/// Generate once per reviewed selection. Only public profile fields enter document metadata.
/// The caller retains the result to publish exactly what the author saw in PDF.js.
pub fn render(book: &Edition, job: &Job, warnings: &mut Vec<String>) -> Result<Vec<u8>, String> {
    job.check()?;
    let profile = &book.profile;
    let layout = &profile.layout;
    let (width, height) = match layout.page_size.as_str() {
        "book" => (432., 648.),
        "a4" => (595.28, 841.89),
        "letter" => (612., 792.),
        _ => return Err("Choose Book, A4 or Letter for the PDF page size.".into()),
    };
    if !(9..=24).contains(&layout.font_size) || layout.spacing > 36 {
        return Err("Choose a 9–24 pt PDF font and paragraph spacing up to 36 pt.".into());
    }
    let fonts = typefaces()?;
    let running_title = if layout.header {
        running_title(&profile.title, &fonts[0].metrics, width - 2. * MARGIN - 46.)?
    } else {
        String::new()
    };
    let mut meta = Metadata::new().title(profile.title.clone());
    if !profile.byline.is_empty() {
        meta = meta.authors(vec![profile.byline.clone()]);
    }
    if !profile.language.is_empty() {
        meta = meta.language(profile.language.clone());
    }
    let mut document = Document::new();
    document.set_metadata(meta);
    let mut pages = Typesetter {
        job,
        document,
        layout,
        fonts,
        running_title,
        width,
        height,
        page: 0,
        fragments: Vec::new(),
        x: MARGIN,
        y: MARGIN,
    };
    let body = layout.font_size as f32;
    let mut tabs = false;
    for (index, section) in book.sections.iter().enumerate() {
        job.progress("Typesetting PDF", index, book.sections.len())?;
        if index > 0 && layout.chapter_break {
            pages.finish_page()?;
        }
        if !section.heading.is_empty() {
            tabs |= section.heading.contains('\t');
            if pages.y + 2.5 * body + body * 1.4 + layout.spacing as f32 > height - MARGIN {
                pages.finish_page()?;
            }
            let heading = Run { text: section.heading.clone(), ..Run::default() };
            pages.paragraph(&[heading], true, body * 1.6)?;
        }
        for block in &section.blocks {
            job.check()?;
            tabs |= block.runs.iter().any(|run| run.text.contains('\t'));
            let heading = block.heading > 0;
            pages.paragraph(&block.runs, heading, if heading { body * 1.25 } else { body })?;
        }
    }
    pages.finish_page()?;
    if pages.page == 0 {
        return Err("There is no printable PDF content in this selection.".into());
    }
    if tabs {
        warnings.push("PDF expands each tab to four spaces.".into());
    }
    job.progress("Finishing PDF", book.sections.len(), book.sections.len())?;
    let bytes = pages
        .document
        .finish()
        .map_err(|_| "Unable to finish the PDF. Review its text and layout.")?;
    job.check()?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::import_export::{Block, Run, Section};

    /// Build approved blocks without opening a project or relying on a platform font.
    fn fixture() -> Edition {
        let mut book = Edition::default();
        book.profile.title = "The Journey".into();
        book.profile.byline = "A. Reader".into();
        book.sections.push(Section { heading: book.profile.title.clone(), blocks: vec![] });
        book.sections.push(Section {
            heading: "North".into(),
            blocks: vec![Block {
                heading: 0,
                runs: vec![
                    Run { text: "Chapter one.\n".into(), ..Run::default() },
                    Run { text: "Winter".into(), bold: true, italic: true, ..Run::default() },
                ],
            }],
        });
        book
    }

    /// lopdf 0.38 recognizes only CMapName, CMapType and CIDSystemInfo in its CMap prolog.
    /// Ignore Krilla's extra version and horizontal-writing metadata in the test parser only.
    /// The actual Unicode mappings, glyph streams, page tree and original PDF bytes stay intact.
    fn parsed(bytes: &[u8]) -> lopdf::Document {
        let mut doc = lopdf::Document::load_mem(bytes).unwrap();
        for object in doc.objects.values_mut() {
            if let Ok(stream) = object.as_stream_mut() {
                let data = stream.get_plain_content().unwrap();
                if data.starts_with(b"%!PS-Adobe-3.0 Resource-CMap") {
                    let content = String::from_utf8(data)
                        .unwrap()
                        .replace("/CMapVersion 1 def\n", "")
                        .replace("/WMode 0 def\n", "");
                    stream.set_plain_content(content.into_bytes());
                }
            }
        }
        doc
    }

    /// Use an independent parser to check embedded fonts, real page breaks and selectable prose.
    #[test]
    fn rendered_pages_have_correct_order_text_and_geometry() {
        let mut book = fixture();
        for (size, width, height) in
            [("book", 432., 648.), ("a4", 595.28, 841.89), ("letter", 612., 792.)]
        {
            book.profile.layout.page_size = size.into();
            let bytes = render(&book, &Job::default(), &mut vec![]).unwrap();
            let doc = parsed(&bytes);
            let pages = doc.get_pages();
            assert_eq!(pages.len(), 2);
            let media = doc
                .get_dictionary(pages[&1])
                .unwrap()
                .get(b"MediaBox")
                .unwrap()
                .as_array()
                .unwrap();
            assert!((media[2].as_float().unwrap() - width).abs() < 0.1);
            assert!((media[3].as_float().unwrap() - height).abs() < 0.1);
            let first = doc.extract_text(&[1]).unwrap();
            let second = doc.extract_text(&[2]).unwrap();
            assert!(first.contains("Journey") && !first.contains("Winter"), "{first:?}");
            assert!(second.contains("North") && second.contains("Winter"), "{second:?}");
            assert!(String::from_utf8_lossy(&bytes).contains("FontFile"));
        }
        book.profile.layout.chapter_break = false;
        book.profile.layout.header = false;
        let bytes = render(&book, &Job::default(), &mut vec![]).unwrap();
        let doc = parsed(&bytes);
        assert_eq!(doc.get_pages().len(), 1);
        assert_eq!(doc.extract_text(&[1]).unwrap().matches("Journey").count(), 1);
    }

    /// A single long token must wrap inside margins even with the largest supported type.
    #[test]
    fn oversized_tokens_wrap_without_losing_text() {
        let mut book = fixture();
        book.profile.layout.font_size = 24;
        book.profile.layout.indent = true;
        book.sections[1].blocks[0].runs[0].text = "W".repeat(1200);
        let bytes = render(&book, &Job::default(), &mut vec![]).unwrap();
        let doc = parsed(&bytes);
        let pages: Vec<_> = doc.get_pages().into_keys().collect();
        assert!(pages.len() >= 4);
        let text = doc.extract_text(&pages).unwrap();
        assert_eq!(text.matches('W').count(), 1201);
        assert!(text.lines().all(|line| line.matches('W').count() < 20));
    }

    /// Refuse missing glyphs instead of shipping blank boxes, and honor cancellation before work.
    #[test]
    fn refuses_missing_glyphs_invalid_geometry_and_cancelled_jobs() {
        let mut book = fixture();
        book.sections[0].heading = "星".into();
        let reason = render(&book, &Job::default(), &mut vec![]).unwrap_err();
        assert!(reason.contains("U+661F") && reason.contains("Libertinus"), "{reason}");
        book.sections[0].heading = "Title".into();
        book.profile.layout.page_size = "unknown".into();
        assert!(render(&book, &Job::default(), &mut vec![]).is_err());
        let job = Job::default();
        job.stopped.store(true, std::sync::atomic::Ordering::Release);
        assert!(render(&fixture(), &job, &mut vec![]).unwrap_err().contains("cancelled"));
    }

    /// Exercise shaping at a non-ASCII byte boundary and verify visible conversion warnings.
    #[test]
    fn unicode_runs_and_explicit_breaks_survive_chunking() {
        let mut book = fixture();
        book.profile.title = "W".repeat(300);
        book.sections[1].blocks[0].runs[0].text = format!("{}\n\tRésumé", "î".repeat(4200));
        let mut warnings = vec![];
        let bytes = render(&book, &Job::default(), &mut warnings).unwrap();
        let doc = parsed(&bytes);
        let pages: Vec<_> = doc.get_pages().into_keys().collect();
        let text = doc.extract_text(&pages).unwrap();
        assert_eq!(text.matches('î').count(), 4200);
        assert!(text.contains("Résumé") && text.contains('…'));
        assert!(warnings.iter().any(|warning| warning.contains("tab")));
        book.sections[1].heading = "שלום".into();
        assert!(render(&book, &Job::default(), &mut vec![]).unwrap_err().contains("left-to-right"));
    }
}
