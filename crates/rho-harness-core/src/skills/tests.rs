use super::*;
use std::path::{Path, PathBuf};
use test_case::test_case;

struct SkillFixture {
    _root: crate::test_support::TestDir,
    config_dir: PathBuf,
    project_dir: PathBuf,
    home_dir: PathBuf,
}

fn fixture() -> SkillFixture {
    let root = crate::test_support::temp_dir();
    let config_dir = root.join("config");
    let project_dir = root.join("project");
    let home_dir = root.join("home");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::create_dir_all(&project_dir).unwrap();
    std::fs::create_dir_all(&home_dir).unwrap();
    SkillFixture {
        _root: root,
        config_dir,
        project_dir,
        home_dir,
    }
}

impl SkillFixture {
    fn user_skills(&self) -> PathBuf {
        self.home_dir.join(".agents/skills")
    }

    fn project_skills(&self) -> PathBuf {
        self.project_dir.join(".agents/skills")
    }

    fn resolve(&self) -> Vec<ResolvedSkill> {
        resolved_skills_for_paths(SkillResolutionPaths {
            project_dir: Some(&self.project_dir),
            home_dir: Some(&self.home_dir),
        })
    }

    fn resolve_user_only(&self) -> Vec<ResolvedSkill> {
        resolved_skills_for_paths(SkillResolutionPaths {
            project_dir: None,
            home_dir: Some(&self.home_dir),
        })
    }
}

fn find<'a>(resolved: &'a [ResolvedSkill], name: &str) -> &'a ResolvedSkill {
    resolved
        .iter()
        .find(|skill| skill.metadata.name == name)
        .unwrap_or_else(|| panic!("skill {name} not resolved"))
}

fn write_skill(dir: &Path, name: &str, body: &str) {
    crate::test_support::write_file(&dir.join(name).join("SKILL.md"), body);
}

#[test]
fn empty_directories_resolve_to_no_skills() {
    assert!(fixture().resolve().is_empty());
}

fn write_ignored_skills(fixture: &SkillFixture) {
    let ignored = [
        (fixture.config_dir.join("skills"), "ignored-config"),
        (fixture.home_dir.join(".config/agents/skills"), "ignored-xdg"),
        (fixture.home_dir.join(".skills"), "ignored-dot-skills"),
    ];
    for (dir, name) in &ignored {
        let content = format!("---\nname: {name}\ndescription: desc\n---\n# Ignored\n");
        write_skill(dir, name, &content);
    }
}

#[test]
fn user_skill_resolves_with_user_origin_and_content() {
    let fixture = fixture();
    let plan_content = "---\nname: plan\ndescription: User plan override\n---\n# Custom Plan\n";
    write_skill(&fixture.user_skills(), "plan", plan_content);
    write_ignored_skills(&fixture);

    let resolved = fixture.resolve_user_only();
    assert_eq!(resolved.len(), 1);
    let plan = find(&resolved, "plan");
    let actual = (
        plan.origin,
        plan.metadata.description.as_str(),
        plan.metadata.location.contains(".agents/skills/plan/SKILL.md"),
    );
    assert_eq!(actual, (SkillOrigin::User, "User plan override", true));
    assert_eq!(std::fs::read_to_string(&plan.metadata.location).unwrap(), plan_content);
}

fn assert_skill_entry(skill: &ResolvedSkill, origin: SkillOrigin, desc: &str, marker: &str) {
    assert_eq!((skill.origin, skill.metadata.description.as_str()), (origin, desc));
    assert!(
        std::fs::read_to_string(&skill.metadata.location)
            .unwrap()
            .contains(marker)
    );
}

fn seed_override_skills(fixture: &SkillFixture) {
    let home = fixture.user_skills();
    write_skill(
        &home,
        "plan",
        "---\nname: plan\ndescription: User plan\n---\n# User Plan\n",
    );
    write_skill(
        &fixture.project_skills(),
        "plan",
        "---\nname: plan\ndescription: Project plan\n---\n# Project Plan\n",
    );
    write_skill(
        &home,
        "team-notes",
        "---\nname: team-notes\ndescription: User notes workflow\n---\n# Notes\n",
    );
}

#[test]
fn project_override_beats_user_and_user_additions_survive() {
    let fixture = fixture();
    seed_override_skills(&fixture);
    let resolved = fixture.resolve();
    assert_skill_entry(
        find(&resolved, "plan"),
        SkillOrigin::Project,
        "Project plan",
        "# Project Plan",
    );
    assert_skill_entry(
        find(&resolved, "team-notes"),
        SkillOrigin::User,
        "User notes workflow",
        "# Notes",
    );
}

#[test]
fn flat_skill_files_use_their_file_stem_as_name() {
    let fixture = fixture();
    crate::test_support::write_file(
        &fixture.project_skills().join("deploy.md"),
        "# Deploy workflow\nPush builds.\n",
    );

    let resolved = fixture.resolve();
    let deploy = find(&resolved, "deploy");
    assert_eq!(deploy.origin, SkillOrigin::Project);
    assert_eq!(deploy.metadata.description, "Push builds.");
    assert!(
        std::fs::read_to_string(&deploy.metadata.location)
            .unwrap()
            .contains("Push builds.")
    );
}

fn seed_agent_skills(user: &Path, proj: &Path) {
    write_skill(
        user,
        "shared-tool",
        "---\nname: shared-tool\ndescription: Global tool\n---\n# Global\n",
    );
    write_skill(
        proj,
        "shared-tool",
        "---\nname: shared-tool\ndescription: Override\n---\n# Override\n",
    );
    write_skill(
        proj,
        "repo-lint",
        "---\nname: repo-lint\ndescription: Lint\n---\n# Lint\n",
    );
}

#[test]
fn agents_skills_user_and_project_resolution() {
    let fixture = fixture();
    seed_agent_skills(&fixture.user_skills(), &fixture.project_skills());

    let resolved = fixture.resolve();
    let shared = find(&resolved, "shared-tool");
    assert_eq!(
        (shared.origin, shared.metadata.description.as_str()),
        (SkillOrigin::Project, "Override")
    );
    assert_eq!(find(&resolved, "repo-lint").origin, SkillOrigin::Project);
}

enum HomeResolver {
    Sync,
    Async,
}

#[test_case(HomeResolver::Sync; "sync")]
#[test_case(HomeResolver::Async; "async matches sync")]
#[tokio::test]
async fn resolved_skills_with_home_respects_explicit_override(resolver: HomeResolver) {
    let fixture = fixture();
    write_skill(
        &fixture.user_skills(),
        "custom-workflow",
        "---\nname: custom-workflow\ndescription: Custom workflow\n---\n# Workflow\n",
    );

    let (project, home) = (Some(fixture.project_dir.as_path()), Some(fixture.home_dir.as_path()));
    let resolved = match resolver {
        HomeResolver::Sync => resolved_skills_with_home(project, home),
        HomeResolver::Async => resolved_skills_with_home_async(project, home).await,
    };
    let skill = find(&resolved, "custom-workflow");
    assert_eq!(skill.origin, SkillOrigin::User);
    assert_eq!(skill.metadata.description, "Custom workflow");
}

#[test]
fn disable_model_invocation_parsed_from_frontmatter() {
    let fixture = fixture();
    write_skill(
        &fixture.user_skills(),
        "slash-only",
        "---\nname: slash-only\ndescription: Slash command only\ndisable-model-invocation: true\n---\n# Slash only\n",
    );
    write_skill(
        &fixture.user_skills(),
        "model-enabled",
        "---\nname: model-enabled\ndescription: Model enabled\ndisable_model_invocation: false\n---\n# Model enabled\n",
    );

    let resolved = fixture.resolve_user_only();
    assert!(find(&resolved, "slash-only").metadata.disable_model_invocation);
    assert!(!find(&resolved, "model-enabled").metadata.disable_model_invocation);
}

#[test]
fn test_is_skill_path() {
    assert!(is_skill_path(Path::new("/home/user/.agents/skills/plan/SKILL.md")));
    assert!(is_skill_path(Path::new("skills/review/SKILL.md")));
    assert!(is_skill_path(Path::new("SKILL.md")));
    assert!(is_skill_path(Path::new("skill.md")));
    assert!(is_skill_path(Path::new(".agents/skills/deploy.md")));
    assert!(is_skill_path(Path::new(".claude/skills/deploy/SKILL.md")));
    assert!(is_skill_path(Path::new(".claude/commands/test.md")));
    assert!(is_skill_path(Path::new("skills/lint.md")));
    assert!(!is_skill_path(Path::new("README.md")));
    assert!(!is_skill_path(Path::new("src/skills/mod.rs")));
    assert!(!is_skill_path(Path::new("docs/skills.txt")));
}

#[test]
fn claude_skills_and_commands_discovered_with_precedence() {
    let fixture = fixture();
    // User claude dirs are ignored
    crate::test_support::write_file(
        &fixture.home_dir.join(".claude/commands/user-cmd.md"),
        "---\ndescription: User claude command\n---\n# User command\n",
    );
    write_skill(
        &fixture.home_dir.join(".claude/skills"),
        "user-skill",
        "---\nname: user-skill\ndescription: User claude skill\n---\n# User claude skill\n",
    );

    // Project claude command
    crate::test_support::write_file(
        &fixture.project_dir.join(".claude/commands/proj-cmd.md"),
        "---\ndescription: Project claude command\n---\n# Proj command\n",
    );

    // Project claude skill overridden by .agents/skills
    write_skill(
        &fixture.project_dir.join(".claude/skills"),
        "shared-skill",
        "---\nname: shared-skill\ndescription: From claude dir\n---\n# Claude\n",
    );
    write_skill(
        &fixture.project_skills(),
        "shared-skill",
        "---\nname: shared-skill\ndescription: From agents dir\n---\n# Agents\n",
    );

    let resolved = fixture.resolve();

    assert!(
        resolved
            .iter()
            .all(|s| s.metadata.name != "user-cmd" && s.metadata.name != "user-skill")
    );

    assert_eq!(find(&resolved, "proj-cmd").origin, SkillOrigin::Project);

    let shared = find(&resolved, "shared-skill");
    assert_eq!(shared.origin, SkillOrigin::Project);
    assert_eq!(shared.metadata.description, "From agents dir");
}
