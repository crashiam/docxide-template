use crate::Pair;

#[derive(Debug, Clone)]
struct Fragment {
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

pub(crate) fn replace_placeholders(xml: &str, pairs: &[Pair]) -> String {
    let fragments = parse_xml(xml);
    if fragments.is_empty() {
        return xml.to_string();
    }

    let span_replacements = parse_fragments(&fragments, pairs);

    let mut xml_string = xml.to_string();
    for (frag_idx, frag) in fragments.iter().enumerate().rev() {
        let mut span_text = xml_string[frag.start..frag.end].to_string();
        let mut replacements = span_replacements[frag_idx].clone();
        replacements.sort_by(|a, b| b.start.cmp(&a.start));

        for rep in replacements {
            let rep_end = rep.end.min(span_text.len());
            span_text = format!(
                "{}{}{}",
                &span_text[..rep.start],
                rep.text,
                &span_text[rep_end..]
            );
        }

        xml_string = format!(
            "{}{}{}",
            &xml_string[..frag.start],
            span_text,
            &xml_string[frag.end..]
        );
    }

    xml_string
}

fn parse_xml(xml: &str) -> Vec<Fragment> {
    let mut fragments: Vec<Fragment> = Vec::new();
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

        fragments.push(Fragment {
            start: pos_content_start,
            end: pos_content_end,
            text: xml[pos_content_start..pos_content_end].to_string(),
        });

        start = pos_content_end + TAG_END.len();
    }

    fragments
}

fn parse_fragments(fragments: &[Fragment], pairs: &[Pair]) -> Vec<Vec<Fragment>> {
    let mut span_replacements: Vec<Vec<Fragment>> = vec![Vec::new(); fragments.len()];
    let concatenated: String = fragments.iter().map(|corp| corp.text.clone()).collect();

    let offset_map: Vec<(usize, usize)> = fragments
        .iter()
        .enumerate()
        .flat_map(|(frag_idx, s)| (0..s.text.len()).map(move |char_offset| (frag_idx, char_offset)))
        .collect();

    for pair in pairs {
        let mut start = 0;
        while let Some(found) = concatenated[start..].find(pair.placeholder) {
            let match_start = start + found;
            let match_end = match_start + pair.placeholder.len();
            if match_start >= offset_map.len() || match_end > offset_map.len() {
                break;
            }

            let (start_span, start_off) = offset_map[match_start];
            let (end_span, _) = offset_map[match_end - 1];
            let end_off_exclusive = offset_map[match_end - 1].1 + 1;

            if start_span == end_span {
                span_replacements[start_span].push(Fragment {
                    start: start_off,
                    end: end_off_exclusive,
                    text: escape_xml(pair.value),
                });
            } else {
                let first_span_text = &fragments[start_span].text;
                span_replacements[start_span].push(Fragment {
                    start: start_off,
                    end: first_span_text.len(),
                    text: escape_xml(pair.value),
                });
                for mid in (start_span + 1)..end_span {
                    let mid_len = fragments[mid].text.len();
                    span_replacements[mid].push(Fragment {
                        start: 0,
                        end: mid_len,
                        text: String::new(),
                    });
                }
                span_replacements[end_span].push(Fragment {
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
