use super::*;
use crate::test_support::write_file;
use test_case::test_case;

fn temp_root(label: &str) -> rho_test_support::TestDir {
    rho_test_support::TestDir::with_prefix(&format!("rho_workflow_{label}_"))
}

#[test]
fn ships_only_the_builtin_audit_and_it_loads_cleanly() {
    let catalog = WorkflowCatalog::discover(None, None);
    let names: Vec<&str> = catalog.bundles.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(names, ["audit"]);
    assert_eq!(catalog.bundles[0].origin, WorkflowOrigin::Builtin);
    assert!(catalog.errors.is_empty(), "{:?}", catalog.errors);
}

#[test]
fn loads_bundles_and_single_files_with_project_overriding_user() {
    let root = temp_root("discover");
    let (home, project) = (root.join("home"), root.join("project"));
    write_file(
        &home.join(".agents/workflows/refine.xml"),
        "<workflow description=\"user\"><run cmd=\"true\"/></workflow>",
    );
    write_file(
        &project.join(".agents/workflows/refine/workflow.xml"),
        "<workflow description=\"project\"><call workflow=\"round\" profile=\"x\"/></workflow>",
    );
    write_file(
        &project.join(".agents/workflows/refine/round.xml"),
        "<workflow><input name=\"profile\"/><agent use=\"implementor\" prompt-file=\"prompts/fix.md\"/></workflow>",
    );
    write_file(
        &project.join(".agents/workflows/refine/prompts/fix.md"),
        "Fix {{profile}}",
    );
    write_file(
        &project.join(".agents/workflows/refine/agents/implementor.md"),
        "---\nname: implementor\ntools: read, edit\n---\nFix things.",
    );

    let catalog = WorkflowCatalog::discover(Some(&project), Some(&home));
    assert!(catalog.errors.is_empty(), "{:?}", catalog.errors);
    let refine = catalog.find("refine").unwrap();
    assert_eq!(refine.origin, WorkflowOrigin::Project);
    assert_eq!(refine.entry.description, "project");
    assert!(refine.workflows.contains_key("round"));
    assert_eq!(
        refine.agents[0].tools.as_deref(),
        Some(&["read".to_string(), "edit".into()][..])
    );
    let (owner, round) = catalog.resolve_call(refine, "round").unwrap();
    assert_eq!(owner.name, "refine");
    assert_eq!(round.inputs[0].name, "profile");
}

fn discover_project_workflows(label: &str, files: &[(&str, &str)]) -> (Vec<String>, String) {
    let root = temp_root(label);
    let dir = root.join(".agents/workflows");
    for (name, text) in files {
        write_file(&dir.join(name), text);
    }
    let catalog = WorkflowCatalog::discover(Some(&root), None);
    let names = catalog.bundles.iter().map(|b| b.name.clone()).collect();
    (names, catalog.errors.join("\n"))
}

#[test]
fn invalid_workflows_are_reported_not_loaded() {
    let (names, errors) = discover_project_workflows(
        "invalid",
        &[
            ("broken.xml", "<workflow><run/></workflow>"),
            ("caller.xml", "<workflow><call workflow=\"ghost\"/></workflow>"),
            ("selfish.xml", "<workflow><call workflow=\"selfish\"/></workflow>"),
            (
                "shape.xml",
                "<workflow><call workflow=\"inner\" nope=\"x\"/></workflow>",
            ),
            (
                "inner.xml",
                "<workflow><input name=\"a\"/><run cmd=\"true\"/></workflow>",
            ),
            ("notes.txt", "ignored"),
        ],
    );
    assert_eq!(names, ["audit", "inner"]);
    for expected in [
        "missing required attribute 'cmd'",
        "unknown workflow 'ghost'",
        "a workflow cannot call itself",
        "'inner' has no input 'nope'",
    ] {
        assert!(errors.contains(expected), "missing '{expected}' in:\n{errors}");
    }
}

#[test]
fn mutual_call_cycles_are_reported_not_loaded() {
    let (names, errors) = discover_project_workflows(
        "cycle",
        &[
            ("a.xml", "<workflow><call workflow=\"b\"/></workflow>"),
            ("b.xml", "<workflow><call workflow=\"c\"/></workflow>"),
            ("c.xml", "<workflow><call workflow=\"a\"/></workflow>"),
            ("leaf.xml", "<workflow><run cmd=\"true\"/></workflow>"),
            ("user.xml", "<workflow><call workflow=\"leaf\"/></workflow>"),
        ],
    );
    assert_eq!(names, ["audit", "leaf", "user"]);
    assert!(errors.contains("a -> b -> c -> a"), "{errors}");
}

#[test_case("../secret"; "parent traversal")]
#[test_case("/etc/passwd"; "absolute path")]
#[test_case(""; "empty path")]
fn prompt_files_cannot_escape_the_workflow_directory(path: &str) {
    let root = temp_root("escape");
    assert!(read_relative(&root, path).is_err());
}
