mod errors;

use std::io::{Cursor, Read, Write};
use std::path::Path;

use crate::errors::TemplateError;

type Replacement<'a> = (&'a str, &'a str);

pub fn build_docx_bytes(
    template_bytes: &[u8],
    replacements: &[Replacement<'_>],
) -> Result<Vec<u8>, TemplateError> {
    let cursor = Cursor::new(template_bytes);
    let mut archive = zip::read::ZipArchive::new(cursor)?;

    let mut output_buf = Cursor::new(Vec::new());
    let mut zip_writer = zip::write::ZipWriter::new(&mut output_buf);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(6));

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let file_name = file.name().to_string();

        let mut contents = Vec::new();
        file.read_to_end(&mut contents)?;

        if file_name.ends_with(".xml") || file_name.ends_with(".rels") {
            let xml = String::from_utf8(contents)?;
            let replaced = replace_placeholders_in_xml(&xml, replacements);
            contents = replaced.into_bytes();
        }

        zip_writer.start_file(&file_name, options)?;
        zip_writer.write_all(&contents)?;
    }

    zip_writer.finish()?;
    Ok(output_buf.into_inner())
}

pub fn save_docx_bytes(
    template_bytes: &[u8],
    output_path: &Path,
    replacements: &[Replacement<'_>],
) -> Result<(), TemplateError> {
    let bytes = build_docx_bytes(template_bytes, replacements)?;
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(output_path, bytes)?;
    Ok(())
}

struct Span {
    start: usize,
    end: usize,
    text: String,
}

const TAG_START_OPEN: &str = "<w:t";
const TAG_START_CLOSE: &str = ">";
const TAG_END: &str = "</w:t>";

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn replace_placeholders_in_xml(xml: &str, replacements: &[Replacement<'_>]) -> String {
    let mut text_spans: Vec<Span> = Vec::new();
    let mut search_start = 0;

    while let Some(tag_start) = xml[search_start..].find(TAG_START_OPEN) {
        let tag_start = search_start + tag_start;

        let content_start = match xml[tag_start..].find(TAG_START_CLOSE) {
            Some(pos) => tag_start + pos + 1,
            None => break,
        };
        let content_end = match xml[content_start..].find(TAG_END) {
            Some(pos) => content_start + pos,
            None => break,
        };

        text_spans.push(Span {
            start: content_start,
            end: content_end,
            text: xml[content_start..content_end].to_string(),
        });

        search_start = content_end + TAG_END.len();
    }

    if text_spans.is_empty() {
        return xml.to_string();
    }

    let concatenated: String = text_spans.iter().map(|s| s.text.clone()).collect();

    let offset_map: Vec<(usize, usize)> = text_spans
        .iter()
        .enumerate()
        .flat_map(|(span_idx, s)| (0..s.text.len()).map(move |char_offset| (span_idx, char_offset)))
        .collect();

    let mut span_replacements: Vec<Vec<(usize, usize, String)>> =
        vec![Vec::new(); text_spans.len()];

    for &(placeholder, value) in replacements {
        let mut start = 0;
        while let Some(found) = concatenated[start..].find(placeholder) {
            let match_start = start + found;
            let match_end = match_start + placeholder.len();
            if match_start >= offset_map.len() || match_end > offset_map.len() {
                break;
            }

            let (start_span, start_off) = offset_map[match_start];
            let (end_span, _) = offset_map[match_end - 1];
            let end_off_exclusive = offset_map[match_end - 1].1 + 1;

            if start_span == end_span {
                span_replacements[start_span].push((
                    start_off,
                    end_off_exclusive,
                    escape_xml(value),
                ));
            } else {
                let first_span_text = &text_spans[start_span].text;
                span_replacements[start_span].push((
                    start_off,
                    first_span_text.len(),
                    escape_xml(value),
                ));
                for mid in (start_span + 1)..end_span {
                    let mid_len = text_spans[mid].text.len();
                    span_replacements[mid].push((0, mid_len, String::new()));
                }
                span_replacements[end_span].push((0, end_off_exclusive, String::new()));
            }
            start = match_end;
        }
    }

    let mut result = xml.to_string();
    for (span_idx, content) in text_spans.iter().enumerate().rev() {
        let mut span_text = result[content.start..content.end].to_string();
        let mut reps = span_replacements[span_idx].clone();
        reps.sort_by(|a, b| b.0.cmp(&a.0));
        for (from, to, replacement) in reps {
            let safe_to = to.min(span_text.len());
            span_text = format!(
                "{}{}{}",
                &span_text[..from],
                replacement,
                &span_text[safe_to..]
            );
        }
        result = format!(
            "{}{}{}",
            &result[..content.start],
            span_text,
            &result[content.end..]
        );
    }

    result
}

#[cfg(test)]
mod tests;
