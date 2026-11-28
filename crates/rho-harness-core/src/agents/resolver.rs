use super::parser::parse_agent_file;
use super::persona::{PersonaMetadata, parse_persona_file};
use super::types::{AgentOrigin, AgentResolutionPaths, ResolvedAgent};
use std::path::{Path, PathBuf};

pub fn resolved_agents(project_dir: Option<&Path>) -> Vec<ResolvedAgent> {
    let fallback = crate::config::dirs_fallback();
    collect_agents(AgentResolutionPaths {
        project_dir,
        home_dir: Some(&fallback),
    })
}

pub async fn resolved_agents_for_paths_async(
    project_dir: Option<PathBuf>,
    home_dir: Option<PathBuf>,
) -> Vec<ResolvedAgent> {
    tokio::task::spawn_blocking(move || {
        collect_agents(AgentResolutionPaths {
            project_dir: project_dir.as_deref(),
            home_dir: home_dir.as_deref(),
        })
    })
    .await
    .unwrap_or_default()
}

/// Personas from `~/.agents/personas` and the project's `.agents/personas`; a project persona
/// replaces a user persona with the same name.
pub fn resolved_personas(project_dir: Option<&Path>) -> Vec<PersonaMetadata> {
    let fallback = crate::config::dirs_fallback();
    resolved_personas_for_paths(AgentResolutionPaths {
        project_dir,
        home_dir: Some(&fallback),
    })
}

pub fn resolved_personas_for_paths(paths: AgentResolutionPaths<'_>) -> Vec<PersonaMetadata> {
    resolve_by_name(
        search_dirs(paths, ".agents/personas", &[".agents/personas"]),
        |path, _| parse_persona_file(path),
        |persona| &persona.name,
    )
}

fn search_dirs(
    paths: AgentResolutionPaths<'_>,
    home_subdir: &str,
    project_subdirs: &[&str],
) -> Vec<(PathBuf, AgentOrigin)> {
    let mut dirs = Vec::new();
    if let Some(home) = paths.home_dir {
        dirs.push((home.join(home_subdir), AgentOrigin::User));
    }
    if let Some(project) = paths.project_dir
        && paths.home_dir != Some(project)
    {
        dirs.extend(
            project_subdirs
                .iter()
                .map(|sub| (project.join(sub), AgentOrigin::Project)),
        );
    }
    dirs
}

fn collect_agents(paths: AgentResolutionPaths<'_>) -> Vec<ResolvedAgent> {
    resolve_by_name(
        search_dirs(paths, ".agents/agents", &[".claude/agents", ".agents/agents"]),
        |path, origin| parse_agent_file(path).map(|metadata| ResolvedAgent { metadata, origin }),
        |agent| &agent.metadata.name,
    )
}

fn resolve_by_name<T>(
    dirs: Vec<(PathBuf, AgentOrigin)>,
    parse: impl Fn(&Path, AgentOrigin) -> Option<T>,
    name: fn(&T) -> &String,
) -> Vec<T> {
    let mut resolved = Vec::new();
    for (dir, origin) in dirs {
        scan_recursive(&dir, &mut |path| {
            if let Some(item) = parse(path, origin) {
                replace_or_push(&mut resolved, item, name);
            }
        });
    }
    resolved.sort_by(|left, right| name(left).cmp(name(right)));
    resolved
}

fn replace_or_push<T>(resolved: &mut Vec<T>, item: T, name: fn(&T) -> &String) {
    match resolved
        .iter()
        .position(|existing| name(existing).eq_ignore_ascii_case(name(&item)))
    {
        Some(idx) => resolved[idx] = item,
        None => resolved.push(item),
    }
}

/// Visits every Markdown file under `dir` in sorted order.
fn scan_recursive(dir: &Path, visit: &mut dyn FnMut(&Path)) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for entry in entries {
        if entry.is_dir() {
            scan_recursive(&entry, visit);
        } else if entry.extension().is_some_and(|ext| ext == "md") {
            visit(&entry);
        }
    }
}
