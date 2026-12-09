//! Reduces a source file to its production code, so pattern checks do not fire on words inside
//! strings, comments or Rust test modules. Line numbers are preserved.

use std::ops::Range;

use tree_sitter::{Language, Node, Parser};

fn language(path: &str) -> Option<Language> {
    match path.rsplit('.').next()? {
        "cs" => Some(tree_sitter_c_sharp::LANGUAGE.into()),
        "py" => Some(tree_sitter_python::LANGUAGE.into()),
        "rs" => Some(tree_sitter_rust::LANGUAGE.into()),
        "ts" => Some(tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()),
        "tsx" => Some(tree_sitter_typescript::LANGUAGE_TSX.into()),
        _ => None,
    }
}

/// `None` when the language has no parser here; the caller then matches the file as it is.
pub fn production_code(path: &str, source: &str) -> Option<String> {
    let mut parser = Parser::new();
    parser.set_language(&language(path)?).ok()?;
    let tree = parser.parse(source, None)?;
    let mut blanked = Vec::new();
    collect(tree.root_node(), source.as_bytes(), &mut blanked);
    let mut bytes = source.as_bytes().to_vec();
    for range in blanked {
        for byte in &mut bytes[range] {
            if *byte != b'\n' && *byte != b'\r' {
                *byte = b' ';
            }
        }
    }
    String::from_utf8(bytes).ok()
}

fn is_text(kind: &str) -> bool {
    matches!(
        kind,
        "comment"
            | "line_comment"
            | "block_comment"
            | "string_content"
            | "string_fragment"
            | "string_literal_content"
            | "raw_string_content"
    )
}

fn marks_a_test(attribute: Node, source: &[u8]) -> bool {
    let text: String = attribute.utf8_text(source).unwrap_or_default().chars().filter(|c| !c.is_whitespace()).collect();
    text == "#[test]" || text.ends_with("::test]") || text.contains("cfg(test)") || text.contains("::test(")
}

fn collect(node: Node, source: &[u8], blanked: &mut Vec<Range<usize>>) {
    if is_text(node.kind()) {
        blanked.push(node.byte_range());
        return;
    }
    let mut cursor = node.walk();
    let mut next_is_test = false;
    for child in node.children(&mut cursor) {
        if child.kind() == "attribute_item" {
            next_is_test |= marks_a_test(child, source);
        } else if next_is_test && !matches!(child.kind(), "line_comment" | "block_comment") {
            blanked.push(child.byte_range());
            next_is_test = false;
        } else {
            collect(child, source, blanked);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::production_code;

    #[test]
    fn words_inside_strings_and_comments_are_not_code() {
        let python = "x = 'eval(1)'  # eval(2)\ny = eval(z)\n";
        let code = production_code("a.py", python).unwrap();
        assert_eq!(code.matches("eval(").count(), 1);
        assert_eq!(code.lines().count(), 2);
    }

    #[test]
    fn code_inside_an_interpolation_is_still_code() {
        let code = production_code("a.ts", "const a = `x ${eval(y)} eval(z)`;\n").unwrap();
        assert_eq!(code.matches("eval(").count(), 1);
    }

    #[test]
    fn rust_test_modules_and_test_functions_are_ignored() {
        let rust = "fn a() { b.unwrap(); }\n#[cfg(test)]\nmod tests {\n    fn t() { c.unwrap(); }\n}\n#[tokio::test]\nasync fn u() { d.unwrap(); }\n";
        let code = production_code("a.rs", rust).unwrap();
        assert_eq!(code.matches("unwrap").count(), 1);
    }

    #[test]
    fn unknown_languages_are_left_to_the_caller() {
        assert!(production_code("a.vue", "x").is_none());
    }
}
