use docxide_template::Context;
use std::path::Path;

fn main() {
    let ctxs = vec![
        vec![
            ("{{ first_name }}", "Maria"),
            ("{{ product_name }}", "lovely"),
        ],
        vec![
            ("{{ first_name }}", "Mario"),
            ("{{ product_name }}", "awesome"),
        ],
    ];

    // The template has this line:
    // Hello {{ first_name }}! This is a test of the {{ product_name }} crate.
    let template = "examples/save_to_file/templates/hello-world.docx";
    let output = Path::new("output/");

    let mut context = Context::new(template).unwrap();
    for ctx in ctxs {
        context.render(&ctx).unwrap();
        context
            .save(&output.join(ctx[0].1).with_extension("docx"))
            .unwrap();
    }
}
