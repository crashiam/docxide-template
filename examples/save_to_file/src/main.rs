use docxide_template::{Context, Pair};
use std::path::Path;

fn main() {
    let ph1 = "{{ first_name }}";
    let ph2 = "{{ product_name }}";

    let pairs = vec![
        vec![(ph1, "Marius").into(), (ph2, "nice").into()],
        vec![Pair::new(ph1, "Maria"), Pair::new(ph2, "lovely")],
        vec![Pair::from((ph1, "Mario")), Pair::from((ph2, "awesome"))],
    ];

    // The template has this line:
    // Hello {{ first_name }}! This is a test of the {{ product_name }} crate.
    let template = "examples/save_to_file/templates/hello-world.docx";
    let output_dir = Path::new("output/");

    let mut context = Context::new(template).unwrap();
    for pair in pairs {
        let filename = output_dir.join(pair[0].value).with_extension("docx");
        context.render(&pair).unwrap();
        context.save(&filename).unwrap();
    }
}
