use docxide_template::{Context, Pair};
use std::path::Path;

fn main() {
    let p1 = "{{ first_name }}";
    let p2 = "{{ product_name }}";
    let pairs = vec![
        vec![(p1, "Marius").into(), (p2, "nice").into()],
        vec![Pair::new(p1, "Maria"), Pair::new(p2, "lovely")],
        vec![Pair::from((p1, "Mario")), Pair::from((p2, "awesome"))],
    ];

    // The template has this line:
    // Hello {{ first_name }}! This is a test of the {{ product_name }} crate.
    let template = "examples/save_to_file/templates/hello-world.docx";
    let output = Path::new("output/");

    let mut context = Context::new(template).unwrap();
    for pair in pairs {
        context.render(&pair).unwrap();
        context
            .save(&output.join(pair[0].value).with_extension("docx"))
            .unwrap();
    }
}
