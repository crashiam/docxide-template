use docxide_template::Context;
use std::path::Path;

fn main() {
    let ctxs = vec![
        vec![
            ("{{ first_name }}", "Maria").into(),
            ("{{ product_name }}", "lovely").into(),
        ],
        vec![
            ("{{ first_name }}", "Mario").into(),
            ("{{ product_name }}", "awesome").into(),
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
            .save(&output.join(ctx[0].value).with_extension("docx"))
            .unwrap();
    }
}
