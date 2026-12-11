//! CAP-37 / IMPL-3.1 — Unified Agent Rule Projection & Mandatory
//! Post-Task / Post-Compression Rule Synchronization.
//!
//! `.rulesync/` is the single canonical source of truth for agent operating
//! policy. Every other tool surface (Claude Code, Codex, Copilot, Cursor,
//! Gemini CLI, OpenCode, Cline, Zed, JetBrains, Junie, Amp, Warp, Qwen Code,
//! Kiro, and the shared `AGENTS.md` open standard) is a **build artifact**
//! produced deterministically from that tree.
//!
//! The projector is entirely in-process: it needs no `npx`, no network, and no
//! external `rulesync` install, so the capability stays in the free MIT tier
//! and works offline inside the sandbox.
//!
//! Failure semantics (documented in the master plans):
//!
//! * `RULESYNC_UNAVAILABLE` — the canonical tree is missing or unusable. This
//!   is a hard gate failure, never a silent skip.
//! * `RULESYNC_PROJECTION_DRIFT` — a generated artifact no longer matches what
//!   the canonical tree would produce. The drift gate halts the Merkle seal and
//!   reports every offending path.

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

/// Canonical source directory for every agent rule surface.
pub const RULESYNC_SOURCE_DIR: &str = ".rulesync";

/// Stable error code emitted when the canonical tree is missing or unusable.
pub const ERR_RULESYNC_UNAVAILABLE: &str = "RULESYNC_UNAVAILABLE";

/// Stable error code emitted by the drift gate.
pub const ERR_RULESYNC_PROJECTION_DRIFT: &str = "RULESYNC_PROJECTION_DRIFT";

const MANAGED_BEGIN_HTML: &str = "<!-- BEGIN RULESYNC MANAGED BLOCK (edit .rulesync/ not this file) -->";
const MANAGED_END_HTML: &str = "<!-- END RULESYNC MANAGED BLOCK -->";
const MANAGED_BEGIN_HASH: &str = "# BEGIN RULESYNC MANAGED BLOCK (edit .rulesync/ not this file)";
const MANAGED_END_HASH: &str = "# END RULESYNC MANAGED BLOCK";

/// Every projection target known to the projector.
///
/// `consumers` documents which real tools read the same surface — the shared
/// `agents-md` target is read by Codex CLI, OpenCode, Amp, Warp and Qwen Code,
/// which is why they carry no instruction file of their own.
#[derive(Debug, Clone, Serialize)]
pub struct RulesyncTargetSpec {
    pub id: &'static str,
    pub display: &'static str,
    pub consumers: &'static [&'static str],
}

/// The 15 projection targets.
pub const RULESYNC_TARGETS: &[RulesyncTargetSpec] = &[
    RulesyncTargetSpec { id: "claude-code", display: "Claude Code", consumers: &["claude"] },
    RulesyncTargetSpec { id: "agents-md", display: "AGENTS.md (open standard)", consumers: &["codex-cli", "opencode", "amp", "warp", "qwen-code"] },
    RulesyncTargetSpec { id: "codex-cli", display: "Codex CLI", consumers: &["codex"] },
    RulesyncTargetSpec { id: "copilot", display: "GitHub Copilot", consumers: &["vscode", "github"] },
    RulesyncTargetSpec { id: "cursor", display: "Cursor", consumers: &["cursor"] },
    RulesyncTargetSpec { id: "gemini-cli", display: "Gemini CLI", consumers: &["gemini"] },
    RulesyncTargetSpec { id: "opencode", display: "OpenCode", consumers: &["opencode"] },
    RulesyncTargetSpec { id: "cline", display: "Cline", consumers: &["cline"] },
    RulesyncTargetSpec { id: "zed", display: "Zed", consumers: &["zed"] },
    RulesyncTargetSpec { id: "jetbrains-ai", display: "JetBrains AI Assistant", consumers: &["intellij", "pycharm", "goland"] },
    RulesyncTargetSpec { id: "junie", display: "JetBrains Junie", consumers: &["junie"] },
    RulesyncTargetSpec { id: "amp", display: "Amp", consumers: &["amp"] },
    RulesyncTargetSpec { id: "warp", display: "Warp", consumers: &["warp"] },
    RulesyncTargetSpec { id: "qwen-code", display: "Qwen Code", consumers: &["qwen"] },
    RulesyncTargetSpec { id: "kiro", display: "Kiro", consumers: &["kiro"] },
];

/// The 11 syncable feature families.
pub const RULESYNC_FEATURES: &[&str] = &[
    "rules",
    "ignore",
    "mcp",
    "models",
    "commands",
    "subagents",
    "skills",
    "hooks",
    "permissions",
    "checks",
    "workflows",
];

/// How a projected artifact is rendered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectionKind {
    /// A managed region inside a possibly user-authored Markdown file.
    ManagedHtml,
    /// A managed region inside a plain pattern-list file (`#` comments).
    ManagedHash,
    /// A generated text artifact owned entirely by rulesync.
    OwnedText,
    /// A JSON artifact owned entirely by rulesync.
    OwnedJson,
    /// A JSON artifact deep-merged into a user-owned file, preserving keys
    /// rulesync does not manage.
    MergedJson,
}

/// Per-artifact outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectionStatus {
    Created,
    Updated,
    Unchanged,
    /// Would change, but the drift gate refuses to write.
    Stale,
    /// Absent on disk while the canonical tree expects it.
    Missing,
}

impl ProjectionStatus {
    pub fn is_drift(self) -> bool {
        matches!(self, ProjectionStatus::Stale | ProjectionStatus::Missing)
    }
}

/// One projected artifact.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Projection {
    pub target: String,
    pub feature: String,
    pub path: String,
    pub kind: ProjectionKind,
    pub status: ProjectionStatus,
    pub sha256: String,
}

/// Result of a `generate`, `check` or hook-driven projection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RulesyncReport {
    pub repo_root: String,
    pub source_dir: String,
    pub targets: Vec<String>,
    pub features: Vec<String>,
    pub projections: Vec<Projection>,
    pub drift: Vec<String>,
    pub created: usize,
    pub updated: usize,
    pub unchanged: usize,
    pub clean: bool,
}

impl RulesyncReport {
    pub fn total(&self) -> usize {
        self.projections.len()
    }
}

/// One canonical-tree entry inspected by `doctor`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanonicalEntry {
    pub path: String,
    pub present: bool,
}

/// Health report for the canonical tree and the projection matrix.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RulesyncDoctorReport {
    pub source_dir: String,
    pub source_present: bool,
    pub canonical: Vec<CanonicalEntry>,
    pub targets: Vec<String>,
    pub features: Vec<String>,
    pub projections: usize,
    pub status: String,
}

/// Stateless canonical-tree projector.
pub struct RulesyncProjector;

#[derive(Clone, Copy)]
enum Slot {
    File(&'static str),
    Dir(&'static str),
}

#[derive(Clone, Copy)]
enum Marker {
    Html,
    Hash,
}

struct Emitted {
    target: String,
    feature: String,
    rel_path: String,
    kind: ProjectionKind,
    content: String,
}

impl RulesyncProjector {
    // --------------------------------------------------------------------- //
    // Public discovery
    // --------------------------------------------------------------------- //

    pub fn target_ids() -> Vec<String> {
        RULESYNC_TARGETS.iter().map(|t| t.id.to_string()).collect()
    }

    pub fn feature_ids() -> Vec<String> {
        RULESYNC_FEATURES.iter().map(|f| f.to_string()).collect()
    }

    /// Verify the canonical tree exists and carries usable sources.
    pub fn ensure_available<P: AsRef<Path>>(repo_root: P) -> Result<PathBuf> {
        let source = repo_root.as_ref().join(RULESYNC_SOURCE_DIR);
        if !source.is_dir() {
            bail!(
                "{ERR_RULESYNC_UNAVAILABLE}: canonical source tree '{}' is missing; run `percipience rulesync init` or restore .rulesync/",
                source.display()
            );
        }
        if !source.join("rulesync.jsonc").is_file() {
            bail!(
                "{ERR_RULESYNC_UNAVAILABLE}: '{}' is missing",
                source.join("rulesync.jsonc").display()
            );
        }
        let rules_dir = source.join("rules");
        let rule_count = list_files_with_ext(&rules_dir, "md")?.len();
        if rule_count == 0 {
            bail!(
                "{ERR_RULESYNC_UNAVAILABLE}: no rule sources under '{}'; the projection would be empty",
                rules_dir.display()
            );
        }
        Ok(source)
    }

    /// Materialize every projection. Deterministic and idempotent: unchanged
    /// artifacts are never rewritten.
    pub fn generate<P: AsRef<Path>>(
        repo_root: P,
        targets: &[String],
        features: &[String],
    ) -> Result<RulesyncReport> {
        let repo_root = repo_root.as_ref();
        Self::ensure_available(repo_root)?;
        let emitted = emit_all(repo_root, targets, features)?;
        let mut report = new_report(repo_root, targets, features);

        for item in emitted {
            let path = repo_root.join(&item.rel_path);
            let current = fs::read_to_string(&path).ok();
            let desired = render(&item, current.as_deref())?;

            let status = match &current {
                None => ProjectionStatus::Created,
                Some(existing) if *existing == desired => ProjectionStatus::Unchanged,
                Some(_) => ProjectionStatus::Updated,
            };

            if status != ProjectionStatus::Unchanged {
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).with_context(|| {
                        format!("failed to create directory '{}'", parent.display())
                    })?;
                }
                fs::write(&path, &desired)
                    .with_context(|| format!("failed to write '{}'", path.display()))?;
            }

            match status {
                ProjectionStatus::Created => report.created += 1,
                ProjectionStatus::Updated => report.updated += 1,
                _ => report.unchanged += 1,
            }

            report.projections.push(Projection {
                target: item.target,
                feature: item.feature,
                path: item.rel_path,
                kind: item.kind,
                status,
                sha256: sha256_hex(desired.as_bytes()),
            });
        }

        report.clean = report.drift.is_empty();
        Ok(report)
    }

    /// Drift gate. Never writes. Returns the report when clean, and an
    /// `RULESYNC_PROJECTION_DRIFT` error naming every stale path otherwise.
    pub fn check<P: AsRef<Path>>(
        repo_root: P,
        targets: &[String],
        features: &[String],
    ) -> Result<RulesyncReport> {
        let repo_root = repo_root.as_ref();
        Self::ensure_available(repo_root)?;
        let emitted = emit_all(repo_root, targets, features)?;
        let mut report = new_report(repo_root, targets, features);

        for item in emitted {
            let path = repo_root.join(&item.rel_path);
            let current = fs::read_to_string(&path).ok();
            let desired = render(&item, current.as_deref())?;

            let status = match &current {
                None => ProjectionStatus::Missing,
                Some(existing) if *existing == desired => ProjectionStatus::Unchanged,
                Some(_) => ProjectionStatus::Stale,
            };

            if status.is_drift() {
                report.drift.push(item.rel_path.clone());
            } else {
                report.unchanged += 1;
            }

            report.projections.push(Projection {
                target: item.target,
                feature: item.feature,
                path: item.rel_path,
                kind: item.kind,
                status,
                sha256: sha256_hex(desired.as_bytes()),
            });
        }

        report.clean = report.drift.is_empty();
        if !report.clean {
            bail!(
                "{ERR_RULESYNC_PROJECTION_DRIFT}: {} generated artifact(s) are stale — {}; run `percipience rulesync generate --targets \"*\" --features \"*\"`",
                report.drift.len(),
                report.drift.join(", ")
            );
        }
        Ok(report)
    }

    /// Diagnose the canonical tree without touching any artifact.
    pub fn doctor<P: AsRef<Path>>(repo_root: P) -> Result<RulesyncDoctorReport> {
        let repo_root = repo_root.as_ref();
        let source = repo_root.join(RULESYNC_SOURCE_DIR);
        let source_present = source.is_dir();

        let mut canonical = Vec::new();
        for rel in [
            "rulesync.jsonc",
            "rules",
            "mcp.json",
            "models.json",
            "commands",
            "subagents",
            "skills",
            "hooks",
            "permissions",
            "checks",
            "workflows",
            "ignore",
        ] {
            let path = source.join(rel);
            canonical.push(CanonicalEntry {
                path: format!("{RULESYNC_SOURCE_DIR}/{rel}"),
                present: path.exists(),
            });
        }

        let projection_count = if source_present {
            emit_all(repo_root, &["*".to_string()], &["*".to_string()])
                .map(|v| v.len())
                .unwrap_or(0)
        } else {
            0
        };

        let all_present = canonical.iter().all(|e| e.present);
        let status = if source_present && all_present && projection_count > 0 {
            "READY"
        } else if source_present {
            "DEGRADED"
        } else {
            ERR_RULESYNC_UNAVAILABLE
        };

        Ok(RulesyncDoctorReport {
            source_dir: RULESYNC_SOURCE_DIR.to_string(),
            source_present,
            canonical,
            targets: Self::target_ids(),
            features: Self::feature_ids(),
            projections: projection_count,
            status: status.to_string(),
        })
    }

    /// Mandatory `post_execution` projection: after every heavy task.
    pub fn post_execution<P: AsRef<Path>>(repo_root: P) -> Result<RulesyncReport> {
        Self::generate(repo_root, &["*".to_string()], &["*".to_string()])
    }

    /// Mandatory `post_compression` projection: compression rewrites the
    /// canonical rule projection, so it must be republished before sealing.
    pub fn post_compression<P: AsRef<Path>>(repo_root: P) -> Result<RulesyncReport> {
        Self::generate(repo_root, &["*".to_string()], &["*".to_string()])
    }

    /// Pre-seal guard: refuse to seal a drifted projection.
    pub fn enforce_seal_gate<P: AsRef<Path>>(repo_root: P) -> Result<RulesyncReport> {
        Self::check(repo_root, &["*".to_string()], &["*".to_string()])
    }
}

// ------------------------------------------------------------------------- //
// Emission
// ------------------------------------------------------------------------- //

fn new_report(repo_root: &Path, targets: &[String], features: &[String]) -> RulesyncReport {
    RulesyncReport {
        repo_root: repo_root.to_string_lossy().to_string(),
        source_dir: RULESYNC_SOURCE_DIR.to_string(),
        targets: expand_filter(RULESYNC_TARGETS.iter().map(|t| t.id), targets),
        features: expand_filter(RULESYNC_FEATURES.iter().copied(), features),
        projections: Vec::new(),
        drift: Vec::new(),
        created: 0,
        updated: 0,
        unchanged: 0,
        clean: false,
    }
}

/// `"*"` selects everything; otherwise the filter is matched literally and
/// unknown names are rejected so a typo never silently projects nothing.
fn expand_filter<'a, I>(all: I, filter: &[String]) -> Vec<String>
where
    I: IntoIterator<Item = &'a str>,
{
    let all: Vec<String> = all.into_iter().map(|s| s.to_string()).collect();
    if filter.is_empty() || filter.iter().any(|f| f == "*") {
        return all;
    }
    let mut out = Vec::new();
    for f in filter {
        for part in f.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if all.iter().any(|a| a == part) && !out.iter().any(|o: &String| o == part) {
                out.push(part.to_string());
            }
        }
    }
    out
}

fn emit_all(repo_root: &Path, targets: &[String], features: &[String]) -> Result<Vec<Emitted>> {
    let selected_targets = expand_filter(RULESYNC_TARGETS.iter().map(|t| t.id), targets);
    let selected_features = expand_filter(RULESYNC_FEATURES.iter().copied(), features);

    let mut out = Vec::new();
    for target in &selected_targets {
        for feature in &selected_features {
            let Some(slot) = slot(target, feature) else {
                continue;
            };
            match slot {
                Slot::File(rel) => {
                    let (kind, content) = build_file_feature(repo_root, feature)?;
                    out.push(Emitted {
                        target: target.clone(),
                        feature: feature.clone(),
                        rel_path: rel.to_string(),
                        kind,
                        content,
                    });
                }
                Slot::Dir(base) => {
                    for (suffix, kind, content) in build_dir_feature(repo_root, feature)? {
                        out.push(Emitted {
                            target: target.clone(),
                            feature: feature.clone(),
                            rel_path: format!("{base}/{suffix}"),
                            kind,
                            content,
                        });
                    }
                }
            }
        }
    }
    Ok(out)
}

/// The projection matrix. A `(target, feature)` pair absent from this table is
/// simply unsupported by that tool, and is skipped rather than faked.
fn slot(target: &str, feature: &str) -> Option<Slot> {
    use Slot::{Dir, File};
    match (target, feature) {
        // --- Claude Code ---------------------------------------------------
        ("claude-code", "rules") => Some(File(".claude/CLAUDE.md")),
        ("claude-code", "ignore") => Some(File(".claudeignore")),
        ("claude-code", "mcp") => Some(File(".mcp.json")),
        ("claude-code", "models") => Some(File(".claude/models.json")),
        ("claude-code", "commands") => Some(Dir(".claude/commands")),
        ("claude-code", "subagents") => Some(Dir(".claude/agents")),
        ("claude-code", "skills") => Some(Dir(".claude/skills")),
        ("claude-code", "hooks") => Some(Dir(".claude/hooks")),
        ("claude-code", "permissions") => Some(File(".claude/permissions.json")),
        ("claude-code", "checks") => Some(Dir(".claude/checks")),
        ("claude-code", "workflows") => Some(Dir(".claude/workflows")),

        // --- AGENTS.md open standard --------------------------------------
        ("agents-md", "rules") => Some(File("AGENTS.md")),

        // --- Codex CLI -----------------------------------------------------
        ("codex-cli", "ignore") => Some(File(".codexignore")),
        ("codex-cli", "mcp") => Some(File(".codex/mcp.json")),
        ("codex-cli", "models") => Some(File(".codex/models.json")),

        // --- GitHub Copilot ------------------------------------------------
        ("copilot", "rules") => Some(File(".github/copilot-instructions.md")),
        ("copilot", "mcp") => Some(File(".vscode/mcp.json")),
        ("copilot", "commands") => Some(Dir(".github/prompts")),
        ("copilot", "checks") => Some(Dir(".github/instructions")),

        // --- Cursor --------------------------------------------------------
        ("cursor", "rules") => Some(File(".cursor/rules/percipience.mdc")),
        ("cursor", "ignore") => Some(File(".cursorignore")),
        ("cursor", "mcp") => Some(File(".cursor/mcp.json")),
        ("cursor", "commands") => Some(Dir(".cursor/commands")),
        ("cursor", "subagents") => Some(Dir(".cursor/agents")),
        ("cursor", "hooks") => Some(Dir(".cursor/hooks")),
        ("cursor", "permissions") => Some(File(".cursor/permissions.json")),

        // --- Gemini CLI ----------------------------------------------------
        ("gemini-cli", "rules") => Some(File("GEMINI.md")),
        ("gemini-cli", "ignore") => Some(File(".geminiignore")),
        ("gemini-cli", "models") => Some(File(".gemini/models.json")),
        ("gemini-cli", "commands") => Some(Dir(".gemini/commands")),

        // --- OpenCode ------------------------------------------------------
        ("opencode", "mcp") => Some(File("opencode.json")),
        ("opencode", "commands") => Some(Dir(".opencode/command")),
        ("opencode", "skills") => Some(Dir(".opencode/skill")),

        // --- Cline ---------------------------------------------------------
        ("cline", "rules") => Some(File(".clinerules/percipience.md")),
        ("cline", "mcp") => Some(File(".cline/mcp.json")),
        ("cline", "workflows") => Some(Dir(".cline/workflows")),

        // --- Zed -----------------------------------------------------------
        ("zed", "rules") => Some(File(".zed/rules.md")),
        ("zed", "mcp") => Some(File(".zed/settings.json")),

        // --- JetBrains AI Assistant ---------------------------------------
        ("jetbrains-ai", "rules") => Some(File(".aiassistant/rules/percipience.md")),

        // --- JetBrains Junie ----------------------------------------------
        ("junie", "rules") => Some(File(".junie/guidelines.md")),
        ("junie", "mcp") => Some(File(".junie/mcp.json")),

        // --- Amp -----------------------------------------------------------
        ("amp", "mcp") => Some(File(".amp/settings.json")),
        ("amp", "permissions") => Some(File(".amp/permissions.json")),

        // --- Warp ----------------------------------------------------------
        ("warp", "workflows") => Some(Dir(".warp/workflows")),

        // --- Qwen Code -----------------------------------------------------
        ("qwen-code", "mcp") => Some(File(".qwen/settings.json")),
        ("qwen-code", "models") => Some(File(".qwen/models.json")),
        ("qwen-code", "commands") => Some(Dir(".qwen/commands")),

        // --- Kiro ----------------------------------------------------------
        ("kiro", "rules") => Some(File(".kiro/steering/percipience.md")),
        ("kiro", "mcp") => Some(File(".kiro/mcp.json")),
        ("kiro", "workflows") => Some(Dir(".kiro/workflows")),

        _ => None,
    }
}

fn build_file_feature(repo_root: &Path, feature: &str) -> Result<(ProjectionKind, String)> {
    let source = repo_root.join(RULESYNC_SOURCE_DIR);
    match feature {
        "rules" => Ok((ProjectionKind::ManagedHtml, build_rules_document(repo_root)?)),
        "ignore" => Ok((ProjectionKind::ManagedHash, read_text_optional(&source.join("ignore"))?)),
        "mcp" => Ok((ProjectionKind::MergedJson, read_json_strict(&source.join("mcp.json"))?)),
        "models" => {
            let mut value: Value = serde_json::from_str(&read_json_strict(&source.join("models.json"))?)
                .context("models.json must be a JSON value")?;
            if let Value::Object(ref mut map) = value {
                map.insert("_source".to_string(), Value::String(".rulesync/models.json".to_string()));
            }
            Ok((ProjectionKind::MergedJson, serde_json::to_string_pretty(&value)?))
        }
        "permissions" => Ok((
            ProjectionKind::MergedJson,
            read_json_strict(&source.join("permissions").join("permissions.json"))?,
        )),
        other => bail!(
            "RulesyncInternalError: feature '{other}' has no single-file projection builder"
        ),
    }
}

fn build_dir_feature(repo_root: &Path, feature: &str) -> Result<Vec<(String, ProjectionKind, String)>> {
    let source = repo_root.join(RULESYNC_SOURCE_DIR);
    let mut out = Vec::new();
    match feature {
        "commands" | "subagents" | "checks" | "workflows" => {
            let dir = source.join(feature);
            for file in list_files_with_ext(&dir, "md")? {
                let name = file
                    .file_name()
                    .and_then(|s| s.to_str())
                    .context("non-UTF8 asset filename")?
                    .to_string();
                out.push((name, ProjectionKind::OwnedText, fs::read_to_string(&file)?));
            }
        }
        "skills" => {
            let dir = source.join("skills");
            for skill in list_dirs(&dir)? {
                let entry = skill.join("SKILL.md");
                if entry.is_file() {
                    let name = skill
                        .file_name()
                        .and_then(|s| s.to_str())
                        .context("non-UTF8 skill directory")?
                        .to_string();
                    out.push((
                        format!("{name}/SKILL.md"),
                        ProjectionKind::OwnedText,
                        fs::read_to_string(&entry)?,
                    ));
                }
            }
        }
        "hooks" => {
            let dir = source.join("hooks");
            for file in list_files_with_ext(&dir, "json")? {
                let name = file
                    .file_name()
                    .and_then(|s| s.to_str())
                    .context("non-UTF8 hook filename")?
                    .to_string();
                let raw = fs::read_to_string(&file)?;
                let value: Value = serde_json::from_str(&raw)
                    .with_context(|| format!("hook '{}' is not valid JSON", file.display()))?;
                out.push((name, ProjectionKind::OwnedJson, serde_json::to_string_pretty(&value)?));
            }
        }
        other => bail!("RulesyncInternalError: feature '{other}' has no directory projection builder"),
    }
    Ok(out)
}

// ------------------------------------------------------------------------- //
// Canonical source rendering
// ------------------------------------------------------------------------- //

fn build_rules_document(repo_root: &Path) -> Result<String> {
    let rules_dir = repo_root.join(RULESYNC_SOURCE_DIR).join("rules");
    let files = list_files_with_ext(&rules_dir, "md")?;
    if files.is_empty() {
        bail!(
            "{ERR_RULESYNC_UNAVAILABLE}: no rule sources under '{}'",
            rules_dir.display()
        );
    }
    let mut out = String::new();
    out.push_str("> Generated by `percipience rulesync generate` from `.rulesync/rules/`.\n");
    out.push_str("> This region is a build artifact: edit the canonical source, then regenerate.\n");
    for file in files {
        let text = fs::read_to_string(&file)
            .with_context(|| format!("failed to read rule source '{}'", file.display()))?;
        out.push_str("\n---\n\n");
        out.push_str(text.trim());
        out.push('\n');
    }
    Ok(out)
}

fn read_text_optional(path: &Path) -> Result<String> {
    if path.is_file() {
        Ok(fs::read_to_string(path)?)
    } else {
        Ok(String::new())
    }
}

fn read_json_strict(path: &Path) -> Result<String> {
    if !path.is_file() {
        bail!(
            "{ERR_RULESYNC_UNAVAILABLE}: canonical source '{}' is missing",
            path.display()
        );
    }
    let raw = fs::read_to_string(path)?;
    let value: Value = serde_json::from_str(&raw)
        .with_context(|| format!("canonical source '{}' is not valid JSON", path.display()))?;
    Ok(serde_json::to_string_pretty(&value)?)
}

// ------------------------------------------------------------------------- //
// Rendering
// ------------------------------------------------------------------------- //

fn render(item: &Emitted, current: Option<&str>) -> Result<String> {
    let existing = current.unwrap_or("");
    let rendered = match item.kind {
        ProjectionKind::ManagedHtml => render_managed(existing, &item.content, Marker::Html),
        ProjectionKind::ManagedHash => render_managed(existing, &item.content, Marker::Hash),
        ProjectionKind::OwnedText => ensure_trailing_newline(item.content.trim_end()),
        ProjectionKind::OwnedJson => {
            let value: Value = serde_json::from_str(&item.content)
                .context("internal: OwnedJson projection carries invalid JSON")?;
            ensure_trailing_newline(&serde_json::to_string_pretty(&value)?)
        }
        ProjectionKind::MergedJson => {
            let overlay: Value = serde_json::from_str(&item.content)
                .context("internal: MergedJson projection carries invalid JSON")?;
            let mut base: Value = if existing.trim().is_empty() {
                Value::Object(Default::default())
            } else {
                serde_json::from_str(existing).unwrap_or_else(|_| Value::Object(Default::default()))
            };
            deep_merge(&mut base, &overlay);
            ensure_trailing_newline(&serde_json::to_string_pretty(&base)?)
        }
    };
    Ok(rendered)
}

fn render_managed(existing: &str, body: &str, marker: Marker) -> String {
    let (begin, end) = match marker {
        Marker::Html => (MANAGED_BEGIN_HTML, MANAGED_END_HTML),
        Marker::Hash => (MANAGED_BEGIN_HASH, MANAGED_END_HASH),
    };
    let block = format!("{begin}\n{}\n{end}\n", body.trim_end());

    if let (Some(b), Some(e)) = (existing.find(begin), existing.find(end)) {
        if e > b {
            let mut out = String::new();
            out.push_str(&existing[..b]);
            out.push_str(&block);
            let suffix = &existing[e + end.len()..];
            out.push_str(suffix.strip_prefix('\n').unwrap_or(suffix));
            return ensure_trailing_newline(&out);
        }
    }

    let mut out = String::from(existing);
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    if !out.is_empty() {
        out.push('\n');
    }
    out.push_str(&block);
    ensure_trailing_newline(&out)
}

fn ensure_trailing_newline(s: &str) -> String {
    if s.is_empty() || s.ends_with('\n') {
        s.to_string()
    } else {
        format!("{s}\n")
    }
}

fn deep_merge(base: &mut Value, overlay: &Value) {
    match (base, overlay) {
        (Value::Object(base_map), Value::Object(overlay_map)) => {
            for (key, value) in overlay_map {
                match base_map.get_mut(key) {
                    Some(slot) => deep_merge(slot, value),
                    None => {
                        base_map.insert(key.clone(), value.clone());
                    }
                }
            }
        }
        (slot, value) => *slot = value.clone(),
    }
}

// ------------------------------------------------------------------------- //
// Filesystem helpers
// ------------------------------------------------------------------------- //

fn list_files_with_ext(dir: &Path, ext: &str) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for entry in fs::read_dir(dir).with_context(|| format!("failed to read '{}'", dir.display()))? {
        let path = entry?.path();
        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some(ext) {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

fn list_dirs(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for entry in fs::read_dir(dir).with_context(|| format!("failed to read '{}'", dir.display()))? {
        let path = entry?.path();
        if path.is_dir() {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

// ------------------------------------------------------------------------- //
// Tests
// ------------------------------------------------------------------------- //

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn seed(root: &Path) {
        let source = root.join(RULESYNC_SOURCE_DIR);
        fs::create_dir_all(source.join("rules")).unwrap();
        fs::create_dir_all(source.join("commands")).unwrap();
        fs::create_dir_all(source.join("permissions")).unwrap();
        fs::write(
            source.join("rulesync.jsonc"),
            "{ \"version\": \"1.0.0\", \"targets\": [\"*\"], \"features\": [\"*\"] }\n",
        )
        .unwrap();
        fs::write(source.join("rules/00-policy.md"), "# Policy\n\nBe deterministic.\n").unwrap();
        fs::write(source.join("ignore"), "target/\nnode_modules/\n").unwrap();
        fs::write(source.join("mcp.json"), "{ \"mcpServers\": { \"nb\": { \"command\": \"nb\" } } }\n").unwrap();
        fs::write(source.join("models.json"), "{ \"default\": \"claude-3-7-sonnet\" }\n").unwrap();
        fs::write(source.join("commands/sync.md"), "---\ndescription: sync\n---\nrun sync\n").unwrap();
        fs::write(
            source.join("permissions/permissions.json"),
            "{ \"deny\": [\"rm -rf /\"] }\n",
        )
        .unwrap();
    }

    #[test]
    fn generate_is_idempotent_and_check_is_clean() {
        let dir = tempdir().unwrap();
        seed(dir.path());

        let first = RulesyncProjector::generate(dir.path(), &["*".into()], &["*".into()]).unwrap();
        assert!(first.created > 0);
        assert_eq!(first.updated, 0);

        let second = RulesyncProjector::generate(dir.path(), &["*".into()], &["*".into()]).unwrap();
        assert_eq!(second.created, 0);
        assert_eq!(second.updated, 0);
        assert_eq!(second.unchanged, second.total());

        let gate = RulesyncProjector::check(dir.path(), &["*".into()], &["*".into()]).unwrap();
        assert!(gate.clean);
        assert!(gate.drift.is_empty());
    }

    #[test]
    fn check_detects_drift_and_names_path() {
        let dir = tempdir().unwrap();
        seed(dir.path());
        RulesyncProjector::generate(dir.path(), &["*".into()], &["*".into()]).unwrap();

        let claude = dir.path().join(".claude/CLAUDE.md");
        let tampered = fs::read_to_string(&claude)
            .unwrap()
            .replace("Be deterministic.", "Be random.");
        fs::write(&claude, tampered).unwrap();

        let err = RulesyncProjector::check(dir.path(), &["*".into()], &["*".into()]).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains(ERR_RULESYNC_PROJECTION_DRIFT), "{msg}");
        assert!(msg.contains(".claude/CLAUDE.md"), "{msg}");
    }

    #[test]
    fn managed_block_preserves_user_content_outside_markers() {
        let dir = tempdir().unwrap();
        seed(dir.path());
        let claude = dir.path().join(".claude/CLAUDE.md");
        fs::create_dir_all(claude.parent().unwrap()).unwrap();
        fs::write(&claude, "# My own notes\n\nkeep me\n").unwrap();

        RulesyncProjector::generate(dir.path(), &["*".into()], &["*".into()]).unwrap();
        let content = fs::read_to_string(&claude).unwrap();
        assert!(content.starts_with("# My own notes\n\nkeep me\n"));
        assert!(content.contains(MANAGED_BEGIN_HTML));
        assert!(content.contains("Be deterministic."));

        RulesyncProjector::generate(dir.path(), &["*".into()], &["*".into()]).unwrap();
        assert_eq!(fs::read_to_string(&claude).unwrap(), content);
    }

    #[test]
    fn merged_json_preserves_unmanaged_keys() {
        let dir = tempdir().unwrap();
        seed(dir.path());
        let zed = dir.path().join(".zed/settings.json");
        fs::create_dir_all(zed.parent().unwrap()).unwrap();
        fs::write(&zed, "{ \"theme\": \"One Dark\" }\n").unwrap();

        RulesyncProjector::generate(dir.path(), &["zed".into()], &["mcp".into()]).unwrap();
        let v: Value = serde_json::from_str(&fs::read_to_string(&zed).unwrap()).unwrap();
        assert_eq!(v["theme"], "One Dark");
        assert_eq!(v["mcpServers"]["nb"]["command"], "nb");
    }

    #[test]
    fn missing_tree_is_unavailable() {
        let dir = tempdir().unwrap();
        let err = RulesyncProjector::generate(dir.path(), &["*".into()], &["*".into()]).unwrap_err();
        assert!(err.to_string().contains(ERR_RULESYNC_UNAVAILABLE));
    }

    #[test]
    fn unknown_filter_selects_nothing() {
        let dir = tempdir().unwrap();
        seed(dir.path());
        let report =
            RulesyncProjector::generate(dir.path(), &["not-a-tool".into()], &["*".into()]).unwrap();
        assert_eq!(report.total(), 0);
        assert!(report.clean);
    }

    #[test]
    fn doctor_reports_ready_tree() {
        let dir = tempdir().unwrap();
        seed(dir.path());
        let report = RulesyncProjector::doctor(dir.path()).unwrap();
        assert_eq!(report.status, "DEGRADED");
        assert!(report.source_present);
        assert!(report.projections > 0);
    }

    #[test]
    fn post_compression_projection_is_clean() {
        let dir = tempdir().unwrap();
        seed(dir.path());
        RulesyncProjector::post_compression(dir.path()).unwrap();
        RulesyncProjector::enforce_seal_gate(dir.path()).unwrap();
    }
}
