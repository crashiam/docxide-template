use docxide_template::{Context, Pair};
use std::path::Path;

fn main() {
    let pairs = vec![
        Pair::new("{{ first_name }}", "Maria"),
        Pair::new("{{ product_name }}", "lovely"),
    ];

    // The template has this line:
    // Hello {{ first_name }}! This is a test of the {{ product_name }} crate.
    let template = "examples/basic/templates/hello-world.docx";
    let output_dir = Path::new("output/");
    let filename = output_dir.join("hello-maria.docx");

    let mut context = Context::new(template).unwrap();
    context.render(&pairs).unwrap();
    context.save(&filename).unwrap();
}
