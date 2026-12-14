//! Sorting of module declarations, `mod name;` (Style Guide: "Version-sort each")

use super::groups::{group_range, item_containers, item_groups, item_range};
use super::sort::VersionName;
use ra_ap_syntax::ast::{HasName, Module};
use ra_ap_syntax::{AstNode, SourceFile, SyntaxKind, SyntaxNode, TextRange};

/// One edit per group of declarations that is not sorted; those in function bodies are kept (as in
/// rustfmt)
pub(super) fn module_edits(file: &SourceFile, source: &str) -> Vec<(TextRange, String)> {
    item_containers(file)
        .filter(|container| container.kind() != SyntaxKind::STMT_LIST)
        .flat_map(|container| item_groups(&container, module_declaration))
        .filter(|group| !group.is_sorted_by_key(module_name))
        .map(|mut group| {
            let range = group_range(&group);
            group.sort_by_cached_key(module_name);
            let lines: Vec<_> = group.iter().map(|item| &source[item_range(item)]).collect();
            (range, lines.join("\n"))
        })
        .collect()
}

fn module_declaration(node: SyntaxNode) -> Option<Module> {
    Module::cast(node).filter(|module| module.item_list().is_none())
}

fn module_name(module: &Module) -> VersionName {
    VersionName::new(&module.name().map_or_else(String::new, |n| n.to_string()))
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::rewrite::rewrite_source;
    use ra_ap_syntax::{Edition, SourceFile};

    fn rewrite_with(config: &Config, source: &str) -> Option<String> {
        let file = SourceFile::parse(source, Edition::CURRENT);
        assert!(file.errors().is_empty());
        rewrite_source(config, &file.tree(), source)
    }

    fn rewrite(source: &str) -> Option<String> {
        rewrite_with(&Config::default(), source)
    }

    #[test]
    fn version_sorted() {
        assert_eq!(
            rewrite("mod v10;\npub mod v9;\nmod r#type;\nmod a;\n").unwrap(),
            "mod a;\nmod r#type;\npub mod v9;\nmod v10;\n"
        );
        assert_eq!(rewrite("mod v9;\nmod  v10;\n"), None);
    }

    #[test]
    fn comments_and_attributes_move_with_item() {
        assert_eq!(
            rewrite("// first\nmod b; // b\n/// a\n#[cfg(x)]\nmod a;\n").unwrap(),
            "// first\n/// a\n#[cfg(x)]\nmod a;\nmod b; // b\n"
        );
    }

    #[test]
    fn groups_end_at_other_lines_and_inline_modules() {
        assert_eq!(rewrite("mod c;\n\nmod b;\n// c\nmod a;\n"), None);
        assert_eq!(rewrite("mod b;\nmod c {}\nmod a;\n"), None);
    }

    #[test]
    fn macro_use_and_skipped_stay() {
        for attr in ["macro_use", "cfg_attr(x, macro_use)", "rustfmt::skip"] {
            let source = format!("mod c;\n#[{attr}]\nmod b;\nmod a;\n");
            assert_eq!(rewrite(&source), None, "{attr}");
        }
    }

    #[test]
    fn function_bodies_stay() {
        assert_eq!(rewrite("fn f() {\n    mod b;\n    mod a;\n}\n"), None);
    }

    #[test]
    fn reorder_modules_off() {
        let config = Config {
            reorder_modules: false,
            ..Config::default()
        };
        assert_eq!(rewrite_with(&config, "mod b;\nmod a;\n"), None);
    }
}
