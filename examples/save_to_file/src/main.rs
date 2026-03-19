use docxide_template::save;
use std::path::Path;

fn main() {
    let ctx = vec![
        ("{{ first_name }}", "Maria"),
        ("{{ product_name }}", "awesome"),
    ];

    // The document has this line:
    // Hello {{ first_name }}! This is a test of the {{ product_name }} crate.
    let document = Path::new("examples/save_to_file/templates/hello-world.docx");
    let output = Path::new("output/out.docx");
    let doc_bytes = std::fs::read(document).unwrap();

    save(&doc_bytes, output, &ctx).unwrap();
}
