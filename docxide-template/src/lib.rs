mod errors;
mod parser;

use std::io::{Cursor, Read, Write};
use std::path::Path;

pub struct Pair<'a> {
    pub placeholder: &'a str,
    pub value: &'a str,
}

impl<'a> Pair<'a> {
    pub fn new(placeholder: &'a str, value: &'a str) -> Self {
        Pair { placeholder, value }
    }
}

impl<'a> From<(&'a str, &'a str)> for Pair<'a> {
    fn from(tuple: (&'a str, &'a str)) -> Self {
        Pair {
            placeholder: tuple.0,
            value: tuple.1,
        }
    }
}

pub struct Context {
    rendered_bytes: Vec<u8>,
    archive: zip::ZipArchive<Cursor<Vec<u8>>>,
}

impl Context {
    pub fn new(template: &str) -> Result<Self, errors::TemplateError> {
        let template_bytes = std::fs::read(template)?;
        let input_buf = Cursor::new(template_bytes);
        let archive = zip::read::ZipArchive::new(input_buf)?;

        Ok(Self {
            rendered_bytes: Vec::new(),
            archive,
        })
    }

    pub fn render(&mut self, pairs: &[Pair]) -> Result<(), errors::TemplateError> {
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
                let replaced = parser::replace_placeholders_in_xml(&xml, pairs);
                contents = replaced.into_bytes();
            }

            zip_writer.start_file(&file_name, options)?;
            zip_writer.write_all(&contents)?;
        }

        zip_writer.finish()?;
        self.rendered_bytes = output_buf.into_inner();

        Ok(())
    }

    pub fn save(&self, output_path: &Path) -> Result<(), errors::TemplateError> {
        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(output_path, &self.rendered_bytes)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests;
