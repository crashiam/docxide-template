mod errors;

use std::io::{Cursor, Read, Write};
use std::path::Path;

use crate::errors::TemplateError;

type Replacement<'a> = (&'a str, &'a str);

pub struct Context {
    rendered_bytes: Vec<u8>,
    archive: zip::ZipArchive<Cursor<Vec<u8>>>,
}

impl Context {
    pub fn new(template: &str) -> Result<Self, TemplateError> {
        let template_bytes = std::fs::read(template)?;
        let input_buf = Cursor::new(template_bytes);
        let archive = zip::read::ZipArchive::new(input_buf)?;

        Ok(Self {
            rendered_bytes: Vec::new(),
            archive,
        })
    }

    pub fn render(&mut self, replacements: &[Replacement<'_>]) -> Result<(), TemplateError> {
        let mut output_buf = Cursor::new(Vec::new());
        let mut zip_writer = zip::write::ZipWriter::new(&mut output_buf);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .compression_level(Some(6));

        for i in 0..self.archive.len() {
            let mut file = self.archive.by_index(i)?;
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
        self.rendered_bytes = output_buf.into_inner();

        Ok(())
    }

    pub fn save(&self, output_path: &Path) -> Result<(), TemplateError> {
        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(output_path, &self.rendered_bytes)?;

        Ok(())
    }
}

#[derive(Clone)]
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
    let corpus = parse_xml(xml);

    if corpus.is_empty() {
        return xml.to_string();
    }

    let span_replacements = parse_corpus(&corpus, replacements);

    let mut result = xml.to_string();
    for (span_idx, content) in corpus.iter().enumerate().rev() {
        let mut span_text = result[content.start..content.end].to_string();
        let mut reps = span_replacements[span_idx].clone();
        reps.sort_by(|a, b| b.start.cmp(&a.start));

        for rep in reps {
            let safe_to = rep.end.min(span_text.len());
            span_text = format!(
                "{}{}{}",
                &span_text[..rep.start],
                rep.text,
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

fn parse_xml(xml: &str) -> Vec<Span> {
    let mut corpus: Vec<Span> = Vec::new();
    let mut start = 0;

    while let Some(pos_tag_start) = xml[start..].find(TAG_START_OPEN) {
        let pos_tag_start = start + pos_tag_start;

        let pos_content_start = match xml[pos_tag_start..].find(TAG_START_CLOSE) {
            Some(pos) => pos_tag_start + pos + 1,
            None => break,
        };
        let pos_content_end = match xml[pos_content_start..].find(TAG_END) {
            Some(pos) => pos_content_start + pos,
            None => break,
        };

        corpus.push(Span {
            start: pos_content_start,
            end: pos_content_end,
            text: xml[pos_content_start..pos_content_end].to_string(),
        });

        start = pos_content_end + TAG_END.len();
    }

    corpus
}

fn parse_corpus(corpus: &[Span], replacements: &[Replacement<'_>]) -> Vec<Vec<Span>> {
    let mut span_replacements: Vec<Vec<Span>> = vec![Vec::new(); corpus.len()];
    let concatenated: String = corpus.iter().map(|corp| corp.text.clone()).collect();

    let offset_map: Vec<(usize, usize)> = corpus
        .iter()
        .enumerate()
        .flat_map(|(span_idx, s)| (0..s.text.len()).map(move |char_offset| (span_idx, char_offset)))
        .collect();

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
                span_replacements[start_span].push(Span {
                    start: start_off,
                    end: end_off_exclusive,
                    text: escape_xml(value),
                });
            } else {
                let first_span_text = &corpus[start_span].text;
                span_replacements[start_span].push(Span {
                    start: start_off,
                    end: first_span_text.len(),
                    text: escape_xml(value),
                });
                for mid in (start_span + 1)..end_span {
                    let mid_len = corpus[mid].text.len();
                    span_replacements[mid].push(Span {
                        start: 0,
                        end: mid_len,
                        text: String::new(),
                    });
                }
                span_replacements[end_span].push(Span {
                    start: 0,
                    end: end_off_exclusive,
                    text: String::new(),
                });
            }
            start = match_end;
        }
    }

    span_replacements
}

#[cfg(test)]
mod tests;
