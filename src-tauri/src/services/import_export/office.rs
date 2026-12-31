//! Offline Word and EPUB adapters. Only the compiler's public edition reaches either writer.
use super::{Edition, Job};
use std::io::{Cursor, Write};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

mod ebook;
mod read;
#[cfg(test)]
mod tests;
mod word;

pub use ebook::epub;
pub use read::read_docx;
/// Local Word comments use the same archive, XML and visibility checks as clean imports.
pub(crate) use read::comments::read_word_comments;
pub(super) use read::read_docx_with_headings;
pub use word::docx;

/// All package members are generated locally, so no source path becomes an archive entry.
struct Package(ZipWriter<Cursor<Vec<u8>>>);

impl Package {
    /// The package stays in memory until the reviewed artifact is published exclusively.
    fn new() -> Self {
        Self(ZipWriter::new(Cursor::new(Vec::new())))
    }

    /// OCF requires a first, uncompressed mimetype entry with no padding or extra fields.
    fn write(&mut self, name: &str, contents: &str) -> Result<(), String> {
        if contents.chars().any(|c| matches!(c, '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}')) {
            return Err("The selected text contains a control character that cannot be represented in this format.".into());
        }
        let method = if name == "mimetype" {
            CompressionMethod::Stored
        } else {
            CompressionMethod::Deflated
        };
        self.0
            .start_file(name, SimpleFileOptions::default().compression_method(method))
            .map_err(|_| "Could not create the book package.")?;
        self.0
            .write_all(contents.as_bytes())
            .map_err(|_| "Could not write the book package.".into())
    }

    /// Finish the central directory before returning a complete artifact.
    fn finish(self, job: &Job) -> Result<Vec<u8>, String> {
        job.check()?;
        self.0
            .finish()
            .map(|cursor| cursor.into_inner())
            .map_err(|_| "Could not finalize the book package.".into())
    }
}

/// Escape public text even when it looks like authored HTML, a link or a field instruction.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}
