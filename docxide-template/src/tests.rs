use crate::*;

#[test]
fn replace_single_run_placeholder() {
    let xml = r#"<w:t>{Name}</w:t>"#;
    let result = parser::replace_placeholders_in_xml(xml, &[("{Name}", "Alice").into()]);
    assert_eq!(result, r#"<w:t>Alice</w:t>"#);
}

#[test]
fn replace_placeholder_split_across_runs() {
    let xml = r#"<w:t>{Na</w:t><w:t>me}</w:t>"#;
    let result = parser::replace_placeholders_in_xml(xml, &[("{Name}", "Alice").into()]);
    assert_eq!(result, r#"<w:t>Alice</w:t><w:t></w:t>"#);
}

#[test]
fn replace_placeholder_with_inner_whitespace() {
    let xml = r#"<w:t>Hello { Name }!</w:t>"#;
    let result = parser::replace_placeholders_in_xml(xml, &[("{ Name }", "Alice").into()]);
    assert_eq!(result, r#"<w:t>Hello Alice!</w:t>"#);
}

#[test]
fn replace_both_whitespace_variants() {
    let xml = r#"<w:t>{Name} and { Name }</w:t>"#;
    let result = parser::replace_placeholders_in_xml(
        xml,
        &[("{Name}", "Alice").into(), ("{ Name }", "Alice").into()],
    );
    assert_eq!(result, r#"<w:t>Alice and Alice</w:t>"#);
}

#[test]
fn replace_multiple_placeholders() {
    let xml = r#"<w:t>Hello {First} {Last}!</w:t>"#;
    let result = parser::replace_placeholders_in_xml(
        xml,
        &[("{First}", "Alice").into(), ("{Last}", "Smith").into()],
    );
    assert_eq!(result, r#"<w:t>Hello Alice Smith!</w:t>"#);
}

#[test]
fn no_placeholders_returns_unchanged() {
    let xml = r#"<w:t>No placeholders here</w:t>"#;
    let result = parser::replace_placeholders_in_xml(xml, &[("{Name}", "Alice").into()]);
    assert_eq!(result, xml);
}

#[test]
fn no_wt_tags_returns_unchanged() {
    let xml = r#"<w:p>plain paragraph</w:p>"#;
    let result = parser::replace_placeholders_in_xml(xml, &[("{Name}", "Alice").into()]);
    assert_eq!(result, xml);
}

#[test]
fn empty_replacements_returns_unchanged() {
    let xml = r#"<w:t>{Name}</w:t>"#;
    let result = parser::replace_placeholders_in_xml(xml, &[]);
    assert_eq!(result, xml);
}

#[test]
fn preserves_wt_attributes() {
    let xml = r#"<w:t xml:space="preserve">{Name}</w:t>"#;
    let result = parser::replace_placeholders_in_xml(xml, &[("{Name}", "Alice").into()]);
    assert_eq!(result, r#"<w:t xml:space="preserve">Alice</w:t>"#);
}

#[test]
fn replace_whitespace_placeholder_split_across_runs() {
    // Mimics Word splitting "{ foo }" across 5 <w:t> tags
    let xml = r#"<w:t>{</w:t><w:t xml:space="preserve"> </w:t><w:t>foo</w:t><w:t xml:space="preserve"> </w:t><w:t>}</w:t>"#;
    let result = parser::replace_placeholders_in_xml(xml, &[("{ foo }", "bar").into()]);
    assert!(
        !result.contains("foo"),
        "placeholder not replaced: {}",
        result
    );
    assert!(result.contains("bar"), "value not present: {}", result);
}

#[test]
fn replace_whitespace_placeholder_with_prooferr_between_runs() {
    // Exact XML from Word: proofErr tag sits between <w:t> runs
    let xml = concat!(
        r#"<w:r><w:t>{foo}</w:t></w:r>"#,
        r#"<w:r><w:t>{</w:t></w:r>"#,
        r#"<w:r><w:t xml:space="preserve"> </w:t></w:r>"#,
        r#"<w:r><w:t>foo</w:t></w:r>"#,
        r#"<w:proofErr w:type="gramEnd"/>"#,
        r#"<w:r><w:t xml:space="preserve"> </w:t></w:r>"#,
        r#"<w:r><w:t>}</w:t></w:r>"#,
    );
    let result = parser::replace_placeholders_in_xml(
        xml,
        &[("{foo}", "bar").into(), ("{ foo }", "bar").into()],
    );
    // Both {foo} and { foo } should be replaced
    assert!(
        !result.contains("foo"),
        "placeholder not replaced: {}",
        result
    );
}

#[test]
fn replace_all_variants_in_full_document() {
    // Mimics HeadFootTest.docx: {header} x2, {foo}, { foo } split, {  foo  } split
    let xml = concat!(
        r#"<w:t>{header}</w:t>"#,
        r#"<w:t>{header}</w:t>"#,
        r#"<w:t>{foo}</w:t>"#,
        // { foo } split across 5 runs
        r#"<w:t>{</w:t>"#,
        r#"<w:t xml:space="preserve"> </w:t>"#,
        r#"<w:t>foo</w:t>"#,
        r#"<w:t xml:space="preserve"> </w:t>"#,
        r#"<w:t>}</w:t>"#,
        // {  foo  } split across 6 runs
        r#"<w:t>{</w:t>"#,
        r#"<w:t xml:space="preserve"> </w:t>"#,
        r#"<w:t xml:space="preserve"> </w:t>"#,
        r#"<w:t>foo</w:t>"#,
        r#"<w:t xml:space="preserve">  </w:t>"#,
        r#"<w:t>}</w:t>"#,
    );
    let result = parser::replace_placeholders_in_xml(
        xml,
        &[
            ("{header}", "TITLE").into(),
            ("{foo}", "BAR").into(),
            ("{ foo }", "BAR").into(),
            ("{  foo  }", "BAR").into(),
        ],
    );
    assert!(
        !result.contains("header"),
        "{{header}} not replaced: {}",
        result,
    );
    assert!(
        !result.contains("foo"),
        "foo variant not replaced: {}",
        result,
    );
}

#[test]
fn duplicate_replacement_does_not_break_later_spans() {
    // {header} appears twice in replacements
    let xml = concat!(
        r#"<w:t>{header}</w:t>"#,
        r#"<w:t>{header}</w:t>"#,
        r#"<w:t>{foo}</w:t>"#,
        r#"<w:t>{</w:t>"#,
        r#"<w:t xml:space="preserve"> </w:t>"#,
        r#"<w:t>foo</w:t>"#,
        r#"<w:t xml:space="preserve"> </w:t>"#,
        r#"<w:t>}</w:t>"#,
    );
    let result = parser::replace_placeholders_in_xml(
        xml,
        &[
            // duplicate {header}
            ("{header}", "TITLE").into(),
            ("{header}", "TITLE").into(),
            ("{foo}", "BAR").into(),
            ("{ foo }", "BAR").into(),
        ],
    );
    // Check if { foo } was replaced despite the duplicate
    assert!(
        !result.contains("foo"),
        "foo not replaced when duplicate header present: {}",
        result,
    );
}

#[test]
fn replace_headfoottest_template() {
    let template_path = "../test-crate/templates/HeadFootTest.docx";
    let check_path = Path::new(&template_path);
    if !check_path.exists() {
        return;
    }

    let mut context = Context::new(template_path).unwrap();

    context
        .render(&[
            ("{header}", "TITLE").into(),
            ("{foo}", "BAR").into(),
            ("{ foo }", "BAR").into(),
            ("{  foo  }", "BAR").into(),
            ("{top}", "TOP").into(),
            ("{bottom}", "BOT").into(),
        ])
        .unwrap();

    let cursor = Cursor::new(&context.rendered_bytes);
    let mut archive = zip::ZipArchive::new(cursor).unwrap();
    let mut doc_xml = String::new();
    archive
        .by_name("word/document.xml")
        .unwrap()
        .read_to_string(&mut doc_xml)
        .unwrap();

    assert!(
        !doc_xml.contains("{header}"),
        "header placeholder not replaced"
    );
    assert!(!doc_xml.contains("{foo}"), "foo placeholder not replaced");
    assert!(
        !doc_xml.contains("{ foo }"),
        "spaced foo placeholder not replaced"
    );
}

#[test]
fn render_produces_valid_zip() {
    let template_path = "../test-crate/templates/HelloWorld.docx";

    let check_path = Path::new(&template_path);
    if !check_path.exists() {
        return;
    }
    let mut context = Context::new(template_path).unwrap();

    context
        .render(&[
            ("{ firstName }", "Test").into(),
            ("{ productName }", "Lib").into(),
        ])
        .unwrap();

    assert!(!context.rendered_bytes.is_empty());
    let cursor = Cursor::new(&context.rendered_bytes);
    let archive = zip::ZipArchive::new(cursor).expect("output should be a valid zip");
    assert!(!archive.is_empty());
}

#[test]
fn escape_xml_special_characters() {
    let xml = r#"<w:t>{Name}</w:t>"#;
    let result = parser::replace_placeholders_in_xml(xml, &[("{Name}", "Alice & Bob").into()]);
    assert_eq!(result, r#"<w:t>Alice &amp; Bob</w:t>"#);

    let result = parser::replace_placeholders_in_xml(xml, &[("{Name}", "<script>").into()]);
    assert_eq!(result, r#"<w:t>&lt;script&gt;</w:t>"#);

    let result = parser::replace_placeholders_in_xml(xml, &[("{Name}", "a < b & c > d").into()]);
    assert_eq!(result, r#"<w:t>a &lt; b &amp; c &gt; d</w:t>"#);

    let result =
        parser::replace_placeholders_in_xml(xml, &[("{Name}", r#"She said "hello""#).into()]);
    assert_eq!(result, r#"<w:t>She said &quot;hello&quot;</w:t>"#);

    let result = parser::replace_placeholders_in_xml(xml, &[("{Name}", "it's").into()]);
    assert_eq!(result, r#"<w:t>it&apos;s</w:t>"#);
}

#[test]
fn escape_xml_split_across_runs() {
    let xml = r#"<w:t>{Na</w:t><w:t>me}</w:t>"#;
    let result = parser::replace_placeholders_in_xml(xml, &[("{Name}", "A&B").into()]);
    assert_eq!(result, r#"<w:t>A&amp;B</w:t><w:t></w:t>"#);
}

#[test]
fn escape_xml_in_headfoottest_template() {
    let template_path = "../test-crate/templates/HeadFootTest.docx";
    let check_path = Path::new(&template_path);
    if !check_path.exists() {
        return;
    }

    let mut context = Context::new(template_path).unwrap();

    context
        .render(&[
            ("{header}", "Tom & Jerry").into(),
            ("{foo}", "x < y").into(),
            ("{ foo }", "x < y").into(),
            ("{  foo  }", "x < y").into(),
            ("{top}", "A > B").into(),
            ("{bottom}", "C & D").into(),
        ])
        .unwrap();

    let cursor = Cursor::new(&context.rendered_bytes);
    let mut archive = zip::ZipArchive::new(cursor).unwrap();
    let mut doc_xml = String::new();
    archive
        .by_name("word/document.xml")
        .unwrap()
        .read_to_string(&mut doc_xml)
        .unwrap();

    assert!(
        !doc_xml.contains("Tom & Jerry"),
        "raw ampersand should be escaped"
    );
    assert!(
        doc_xml.contains("Tom &amp; Jerry"),
        "escaped value should be present"
    );
    assert!(
        !doc_xml.contains("x < y"),
        "raw less-than should be escaped"
    );
}

#[test]
fn render_replaces_content() {
    let template_path = "../test-crate/templates/HelloWorld.docx";
    let check_path = Path::new(&template_path);
    if !check_path.exists() {
        return;
    }

    let mut context = Context::new(template_path).unwrap();

    context
        .render(&[
            ("{ firstName }", "Alice").into(),
            ("{ productName }", "Docxide").into(),
        ])
        .unwrap();

    let cursor = Cursor::new(&context.rendered_bytes);
    let mut archive = zip::ZipArchive::new(cursor).unwrap();
    let mut doc_xml = String::new();
    archive
        .by_name("word/document.xml")
        .unwrap()
        .read_to_string(&mut doc_xml)
        .unwrap();
    assert!(doc_xml.contains("Alice"));
    assert!(doc_xml.contains("Docxide"));
    assert!(!doc_xml.contains("firstName"));
    assert!(!doc_xml.contains("productName"));
}
