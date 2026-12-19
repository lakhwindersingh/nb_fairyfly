//! Layerable Plan Dependency DAG (predecessor / successor resolution).
//!
//! Plans in `.nb/plan/**/MANIFEST.yaml` carry a `plan_dag` block:
//!
//! ```yaml
//! plan_dag:
//!   layer: 2
//!   predecessors:
//!     - plan_id: master_parent_framework
//!       consumes: { capabilities: [...], specs: [...] }   # optional
//!   successors: [domain_saas_portal]
//!   emits:
//!     capabilities: [...]
//!     specs: [...]
//! ```
//!
//! A *predecessor* must be implemented before this plan can be. A plan's
//! consumed surface defaults to the union of every predecessor's `emits`,
//! unless an edge names an explicit `consumes` subset.
//!
//! This module discovers the graph, validates it (existence, symmetry, layer
//! ordering, acyclicity, consumption validity), and resolves the ordered
//! implementation chain for any requested plan: all transitive predecessors in
//! topological order, then the requested plan itself.
//!
//! The **canonical source of truth** for the graph is the materialized
//! `plan_dag` block in every manifest. It is produced by
//! `.nb/plan/scripts/build_plan_dag.py` from `dependencies.requires`; this
//! module reads and enforces it, it never re-derives edges.

use anyhow::{bail, Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

/// Error code emitted when the on-disk DAG is structurally invalid.
pub const ERR_PLAN_DAG_INVALID: &str = "PLAN_DAG_INVALID";
/// Error code emitted when a requested plan is unknown.
pub const ERR_PLAN_DAG_UNKNOWN_PLAN: &str = "PLAN_DAG_UNKNOWN_PLAN";
/// Error code emitted when a predecessor is not implemented and the caller
/// asked only for the target.
pub const ERR_PLAN_DAG_UNIMPLEMENTED_PREDECESSOR: &str = "PLAN_DAG_UNIMPLEMENTED_PREDECESSOR";
/// Error code emitted when a plan's markdown headers or manifest lack uniform
/// required DAG integration blocks (`maturity`, `semantic_parity`,
/// `autonomous_execution`, `plan_dag`).
pub const ERR_PLAN_HEADER_NON_UNIFORM: &str = "PLAN_HEADER_NON_UNIFORM";

/// Required top-level YAML front-matter blocks for uniform DAG integration.
pub const UNIFORM_HEADER_BLOCKS: &[&str] = &[
    "maturity",
    "semantic_parity",
    "autonomous_execution",
    "plan_dag",
];

/// The subset of a predecessor's emitted surface this plan consumes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Consumption {
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub specs: Vec<String>,
}

/// One incoming edge in the DAG.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanEdge {
    pub plan_id: String,
    /// `None` means "consumes the predecessor's full emitted surface".
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub consumes: Option<Consumption>,
}

/// The capability/spec surface a plan emits or consumes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PlanSurface {
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub specs: Vec<String>,
}

/// The materialized `plan_dag` block of a single manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanDagBlock {
    #[serde(default)]
    pub layer: i64,
    #[serde(default)]
    pub predecessors: Vec<PlanEdge>,
    #[serde(default)]
    pub successors: Vec<String>,
    #[serde(default)]
    pub emits: PlanSurface,
}

/// A fully resolved DAG node (manifest + edges + implementation state).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanDagNode {
    pub plan_id: String,
    #[serde(skip_serializing_if = "String::is_empty", default)]
    pub plan_name: String,
    pub plan_dir: PathBuf,
    pub layer: i64,
    pub predecessors: Vec<PlanEdge>,
    pub successors: Vec<String>,
    pub emits: PlanSurface,
    /// True when the manifest's maturity marks the plan as completed.
    pub implemented: bool,
    #[serde(skip_serializing_if = "String::is_empty", default)]
    pub maturity_stage: String,
}

/// The whole discovered and validated plan DAG.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanDag {
    pub nodes: BTreeMap<String, PlanDagNode>,
}

impl PlanDag {
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn get(&self, plan_id: &str) -> Option<&PlanDagNode> {
        self.nodes.get(plan_id)
    }

    /// Plans with no predecessors.
    pub fn roots(&self) -> Vec<&PlanDagNode> {
        self.nodes
            .values()
            .filter(|n| n.predecessors.is_empty())
            .collect()
    }

    /// Plans with no successors.
    pub fn leaves(&self) -> Vec<&PlanDagNode> {
        self.nodes
            .values()
            .filter(|n| n.successors.is_empty())
            .collect()
    }

    /// Topologically ordered list of every plan id (Kahn), deterministic.
    pub fn topological_order(&self) -> Result<Vec<String>> {
        let mut in_degree: BTreeMap<String, usize> = self
            .nodes
            .keys()
            .map(|id| (id.clone(), 0usize))
            .collect();
        let mut adjacency: BTreeMap<String, Vec<String>> = BTreeMap::new();

        for (id, node) in &self.nodes {
            for pred in &node.predecessors {
                if self.nodes.contains_key(&pred.plan_id) {
                    adjacency
                        .entry(pred.plan_id.clone())
                        .or_default()
                        .push(id.clone());
                    *in_degree.entry(id.clone()).or_insert(0) += 1;
                }
            }
        }

        let mut queue: VecDeque<String> = in_degree
            .iter()
            .filter(|(_, deg)| **deg == 0)
            .map(|(id, _)| id.clone())
            .collect();
        let mut ordered = Vec::new();
        while let Some(current) = queue.pop_front() {
            ordered.push(current.clone());
            if let Some(successors) = adjacency.get(&current) {
                for successor in successors {
                    if let Some(deg) = in_degree.get_mut(successor) {
                        *deg -= 1;
                        if *deg == 0 {
                            queue.push_back(successor.clone());
                        }
                    }
                }
            }
        }

        if ordered.len() != self.nodes.len() {
            let cyclic: Vec<&String> = in_degree
                .iter()
                .filter(|(_, deg)| **deg > 0)
                .map(|(id, _)| id)
                .collect();
            bail!("{ERR_PLAN_DAG_INVALID}: cycle detected among {cyclic:?}");
        }
        Ok(ordered)
    }

    /// Ordered implementation chain for `target`: every transitive
    /// predecessor in topological order, then the target itself last.
    pub fn resolve_chain(&self, target: &str) -> Result<Vec<String>> {
        if !self.nodes.contains_key(target) {
            bail!("{ERR_PLAN_DAG_UNKNOWN_PLAN}: '{target}' is not a known plan");
        }

        // Collect the transitive predecessor closure.
        let mut required: BTreeSet<String> = BTreeSet::new();
        let mut stack = vec![target.to_string()];
        while let Some(current) = stack.pop() {
            let node = self
                .nodes
                .get(&current)
                .with_context(|| format!("{ERR_PLAN_DAG_UNKNOWN_PLAN}: '{current}'"))?;
            for pred in &node.predecessors {
                if required.insert(pred.plan_id.clone()) {
                    stack.push(pred.plan_id.clone());
                }
            }
        }
        required.insert(target.to_string());

        // Topological order, filtered to the closure.
        let ordered = self.topological_order()?;
        Ok(ordered
            .into_iter()
            .filter(|id| required.contains(id))
            .collect())
    }

    /// Ordered implementation chain for `target`, annotated with whether each
    /// step still needs implementation.
    pub fn resolve_steps(&self, target: &str) -> Result<Vec<PlanStep>> {
        let mut steps = Vec::new();
        for plan_id in self.resolve_chain(target)? {
            let node = self
                .nodes
                .get(&plan_id)
                .expect("resolve_chain only returns known plans");
            steps.push(PlanStep {
                plan_id: plan_id.clone(),
                layer: node.layer,
                implemented: node.implemented,
                role: if plan_id == target {
                    StepRole::Target
                } else {
                    StepRole::Predecessor
                },
            });
        }
        Ok(steps)
    }

    /// Unimplemented plans inside a resolution chain, in execution order.
    pub fn pending_steps(&self, target: &str) -> Result<Vec<PlanStep>> {
        Ok(self
            .resolve_steps(target)?
            .into_iter()
            .filter(|step| !step.implemented)
            .collect())
    }

    /// Validate structural invariants of the on-disk DAG.
    ///
    /// Checks: predecessor existence, bidirectional symmetry, layer ordering
    /// (`layer(child) > layer(parent)`), no self-edges, acyclic, and that any
    /// explicit `consumes` subset is actually emitted by the predecessor.
    pub fn validate(&self) -> Result<()> {
        let mut problems: Vec<String> = Vec::new();

        for (id, node) in &self.nodes {
            if node.predecessors.iter().any(|p| p.plan_id == *id) {
                problems.push(format!("{id}: lists itself as its own predecessor"));
            }

            for pred in &node.predecessors {
                let Some(parent) = self.nodes.get(&pred.plan_id) else {
                    problems.push(format!(
                        "{id}: predecessor '{}' does not exist",
                        pred.plan_id
                    ));
                    continue;
                };
                if parent.layer >= node.layer {
                    problems.push(format!(
                        "{id}: layer {} is not greater than predecessor '{}' layer {}",
                        node.layer, pred.plan_id, parent.layer
                    ));
                }
                if !parent.successors.iter().any(|s| s == id) {
                    problems.push(format!(
                        "{id}: predecessor '{}' does not list {id} as a successor",
                        pred.plan_id
                    ));
                }
                if let Some(consumes) = &pred.consumes {
                    for capability in &consumes.capabilities {
                        if !parent.emits.capabilities.iter().any(|c| c == capability) {
                            problems.push(format!(
                                "{id}: consumes capability '{capability}' not emitted by '{}'",
                                pred.plan_id
                            ));
                        }
                    }
                    for spec in &consumes.specs {
                        if !parent.emits.specs.iter().any(|s| s == spec) {
                            problems.push(format!(
                                "{id}: consumes spec '{spec}' not emitted by '{}'",
                                pred.plan_id
                            ));
                        }
                    }
                }
            }

            for successor in &node.successors {
                match self.nodes.get(successor) {
                    None => problems.push(format!(
                        "{id}: successor '{successor}' does not exist"
                    )),
                    Some(child) => {
                        if !child.predecessors.iter().any(|p| p.plan_id == *id) {
                            problems.push(format!(
                                "{id}: successor '{successor}' does not list {id} as a predecessor"
                            ));
                        }
                    }
                }
            }
        }

        if problems.is_empty() {
            // Also force a cycle check.
            self.topological_order()?;
            return Ok(());
        }

        for problem in &problems {
            eprintln!("  • {problem}");
        }
        bail!(
            "{ERR_PLAN_DAG_INVALID}: {} structural problem(s) in the plan DAG",
            problems.len()
        );
    }
}

/// Why a plan appears in a resolution chain.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StepRole {
    Predecessor,
    Target,
}

/// One step of a resolved implementation chain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanStep {
    pub plan_id: String,
    pub layer: i64,
    pub implemented: bool,
    pub role: StepRole,
}

impl PlanStep {
    /// The action the `plan implement` orchestration takes for this step.
    pub fn action(&self) -> &'static str {
        if self.implemented {
            "skip"
        } else {
            "implement"
        }
    }
}

/// Persistent record of plans implemented through the CLI.
///
/// Implementation status is normally read from each manifest's `maturity`
/// block; the ledger records the explicit `plan implement` invocations so a
/// resumed session can see *how* a plan became implemented without mutating
/// the manifest's declared maturity.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlanDagLedger {
    #[serde(default)]
    pub entries: BTreeMap<String, PlanDagLedgerEntry>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub last_updated: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanDagLedgerEntry {
    pub plan_id: String,
    pub implemented_at: DateTime<Utc>,
    pub requested_by: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub ledger: Option<String>,
}

impl PlanDagLedger {
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(path)
            .with_context(|| format!("reading plan DAG ledger at {}", path.display()))?;
        if raw.trim().is_empty() {
            return Ok(Self::default());
        }
        Ok(serde_json::from_str(&raw)
            .with_context(|| format!("parsing plan DAG ledger at {}", path.display()))?)
    }

    pub fn save(&mut self, path: &Path) -> Result<()> {
        self.last_updated = Some(Utc::now());
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn record(&mut self, plan_id: &str, requested_by: &str, ledger: Option<String>) {
        self.entries.insert(
            plan_id.to_string(),
            PlanDagLedgerEntry {
                plan_id: plan_id.to_string(),
                implemented_at: Utc::now(),
                requested_by: requested_by.to_string(),
                ledger,
            },
        );
    }
}

/// Discovery + resolution engine for the plan DAG.
pub struct PlanDagResolver;

impl PlanDagResolver {
    /// Discover every `MANIFEST.yaml` under `plan_root` (skipping `templates/`
    /// and `archive/`) and build the validated DAG.
    pub fn discover<P: AsRef<Path>>(plan_root: P) -> Result<PlanDag> {
        let plan_root = plan_root.as_ref();
        if !plan_root.is_dir() {
            bail!(
                "{ERR_PLAN_DAG_INVALID}: plan root '{}' is not a directory",
                plan_root.display()
            );
        }

        let mut nodes = BTreeMap::new();
        for manifest_path in collect_manifests(plan_root)? {
            let node = parse_manifest(&manifest_path)?;
            if nodes.contains_key(&node.plan_id) {
                bail!(
                    "{ERR_PLAN_DAG_INVALID}: duplicate plan_id '{}' at {}",
                    node.plan_id,
                    manifest_path.display()
                );
            }
            nodes.insert(node.plan_id.clone(), node);
        }

        if nodes.is_empty() {
            bail!(
                "{ERR_PLAN_DAG_INVALID}: no plan manifests found under {}",
                plan_root.display()
            );
        }

        let dag = PlanDag { nodes };
        dag.validate()?;
        Ok(dag)
    }

    /// Inspect every plan directory under `plan_root` and evaluate whether
    /// `concise.md`, `detailed.md`, and `MANIFEST.yaml` carry uniform header
    /// blocks (`maturity`, `semantic_parity`, `autonomous_execution`, `plan_dag`).
    pub fn evaluate_headers<P: AsRef<Path>>(plan_root: P) -> Result<PlanHeaderAuditReport> {
        let plan_root = plan_root.as_ref();
        if !plan_root.is_dir() {
            bail!(
                "{ERR_PLAN_DAG_INVALID}: plan root '{}' is not a directory",
                plan_root.display()
            );
        }

        let plan_dirs = collect_plan_dirs(plan_root)?;
        let mut issues = Vec::new();

        for plan_dir in &plan_dirs {
            let plan_id = resolve_plan_id_for_dir(plan_dir);
            let rel_dir = plan_dir
                .strip_prefix(plan_root)
                .unwrap_or(plan_dir)
                .display()
                .to_string();

            let manifest_path = plan_dir.join("MANIFEST.yaml");
            if manifest_path.is_file() {
                if let Ok(raw) = fs::read_to_string(&manifest_path) {
                    if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&raw) {
                        if let Some(issue) = check_yaml_header_mapping(
                            &plan_id,
                            &format!("{rel_dir}/MANIFEST.yaml"),
                            &val,
                        ) {
                            issues.push(issue);
                        }
                    }
                }
            } else {
                issues.push(PlanHeaderIssue {
                    plan_id: plan_id.clone(),
                    file: format!("{rel_dir}/MANIFEST.yaml"),
                    missing_blocks: UNIFORM_HEADER_BLOCKS.iter().map(|s| s.to_string()).collect(),
                    incomplete_fields: vec!["MANIFEST.yaml is missing".to_string()],
                    remediation_prompt: format!(
                        "ACTION_REQUIRED: Create '{rel_dir}/MANIFEST.yaml' with schema v3.0.0 blocks (maturity, semantic_parity, autonomous_execution, plan_dag) and run `python3 .nb/plan/scripts/build_plan_dag.py`."
                    ),
                });
            }

            for doc in ["concise.md", "detailed.md"] {
                let doc_path = plan_dir.join(doc);
                let rel_file = format!("{rel_dir}/{doc}");
                if !doc_path.is_file() {
                    continue;
                }
                let raw = fs::read_to_string(&doc_path)
                    .with_context(|| format!("reading {}", doc_path.display()))?;
                match extract_markdown_frontmatter(&raw) {
                    Some(Ok(val)) => {
                        if let Some(issue) = check_yaml_header_mapping(&plan_id, &rel_file, &val) {
                            issues.push(issue);
                        }
                    }
                    Some(Err(err)) => {
                        issues.push(PlanHeaderIssue {
                            plan_id: plan_id.clone(),
                            file: rel_file.clone(),
                            missing_blocks: UNIFORM_HEADER_BLOCKS
                                .iter()
                                .map(|s| s.to_string())
                                .collect(),
                            incomplete_fields: vec![format!("invalid YAML front-matter: {err}")],
                            remediation_prompt: format!(
                                "ACTION_REQUIRED: Fix YAML front-matter syntax in '{rel_file}' and ensure it includes maturity, semantic_parity, autonomous_execution, and plan_dag blocks."
                            ),
                        });
                    }
                    None => {
                        issues.push(PlanHeaderIssue {
                            plan_id: plan_id.clone(),
                            file: rel_file.clone(),
                            missing_blocks: UNIFORM_HEADER_BLOCKS
                                .iter()
                                .map(|s| s.to_string())
                                .collect(),
                            incomplete_fields: vec!["missing YAML front-matter (--- ... ---)".to_string()],
                            remediation_prompt: format!(
                                "ACTION_REQUIRED: Add YAML front-matter to '{rel_file}' containing maturity, semantic_parity, autonomous_execution, and plan_dag blocks, then run `python3 .nb/plan/scripts/build_plan_dag.py`."
                            ),
                        });
                    }
                }
            }
        }

        Ok(PlanHeaderAuditReport {
            plan_root: plan_root.display().to_string(),
            total_plans: plan_dirs.len(),
            non_uniform_plans: issues
                .iter()
                .map(|i| i.plan_id.clone())
                .collect::<BTreeSet<_>>()
                .len(),
            uniform: issues.is_empty(),
            issues,
        })
    }

    /// Force evaluation of plan headers and fail with `PLAN_HEADER_NON_UNIFORM`
    /// and actionable remediation instructions for agents/users if any plan
    /// lacks uniform `maturity`, `semantic_parity`, `autonomous_execution`, or
    /// `plan_dag` blocks.
    pub fn enforce_uniform_headers<P: AsRef<Path>>(plan_root: P) -> Result<PlanHeaderAuditReport> {
        let report = Self::evaluate_headers(plan_root)?;
        if !report.uniform {
            let mut summary = String::new();
            for issue in &report.issues {
                summary.push_str(&format!(
                    "\n  - [{}] {} (missing blocks: {:?}; incomplete: {:?})\n    -> {}",
                    issue.plan_id,
                    issue.file,
                    issue.missing_blocks,
                    issue.incomplete_fields,
                    issue.remediation_prompt
                ));
            }
            bail!(
                "{ERR_PLAN_HEADER_NON_UNIFORM}: {} plan(s) have non-uniform headers and must be updated before DAG integration:{summary}",
                report.non_uniform_plans
            );
        }
        Ok(report)
    }
}

pub const ERR_PLAN_INTEGRATION_LIMIT_EXCEEDED: &str = "PLAN_INTEGRATION_LIMIT_EXCEEDED";
pub const ERR_PLAN_LINE_LIMIT_EXCEEDED: &str = "PLAN_LINE_LIMIT_EXCEEDED";

/// Per-plan breakdown inside an integration maturity evaluation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanNodeMaturity {
    pub plan_id: String,
    pub layer: i64,
    pub status: String,
    pub concise_lines: usize,
    pub within_line_limit: bool,
    pub header_uniform: bool,
}

/// Integration maturity & tier-restriction report produced by `PlanIntegrationEvaluator`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanIntegrationMaturityReport {
    pub target_plan_id: String,
    pub integrated_plans: usize,
    pub max_integrated_plans: u32,
    pub max_plan_lines: u32,
    pub max_observed_lines: usize,
    pub within_plan_limit: bool,
    pub within_line_limit: bool,
    pub headers_uniform: bool,
    pub dag_valid: bool,
    pub implemented_count: usize,
    pub maturity_score: f64,
    pub maturity_grade: String,
    pub nodes: Vec<PlanNodeMaturity>,
    pub violations: Vec<String>,
}

/// Evaluates plan integration maturity and enforces tier-based plan quotas.
pub struct PlanIntegrationEvaluator;

impl PlanIntegrationEvaluator {
    pub fn evaluate_integration<P: AsRef<Path>>(
        plan_root: P,
        target_plan_id: &str,
        max_integrated_plans: u32,
        max_plan_lines: u32,
    ) -> Result<PlanIntegrationMaturityReport> {
        let root = plan_root.as_ref();
        let dag = PlanDagResolver::discover(root)?;
        let dag_valid = dag.validate().is_ok();
        let chain = dag.resolve_chain(target_plan_id)?;
        let header_audit = PlanDagResolver::evaluate_headers(root)?;

        let mut issue_plan_ids = std::collections::HashSet::new();
        for issue in &header_audit.issues {
            issue_plan_ids.insert(issue.plan_id.clone());
        }

        let mut violations = Vec::new();
        let integrated_plans = chain.len();
        let within_plan_limit = (integrated_plans as u32) <= max_integrated_plans;
        if !within_plan_limit {
            violations.push(format!(
                "{ERR_PLAN_INTEGRATION_LIMIT_EXCEEDED}: integrating '{}' requires {} plans, exceeding tier limit of {}",
                target_plan_id, integrated_plans, max_integrated_plans
            ));
        }

        let mut nodes = Vec::with_capacity(integrated_plans);
        let mut max_observed_lines = 0usize;
        let mut all_within_lines = true;
        let mut all_headers_uniform = true;
        let mut implemented_count = 0usize;

        for pid in &chain {
            let node = dag
                .get(pid)
                .ok_or_else(|| anyhow::anyhow!("{ERR_PLAN_DAG_UNKNOWN_PLAN}: {pid}"))?;
            let concise_path = node.plan_dir.join("concise.md");
            let concise_lines = std::fs::read_to_string(&concise_path)
                .map(|s| s.lines().count())
                .unwrap_or(0);
            if concise_lines > max_observed_lines {
                max_observed_lines = concise_lines;
            }
            let node_within_lines = (concise_lines as u32) <= max_plan_lines;
            if !node_within_lines {
                all_within_lines = false;
                violations.push(format!(
                    "{ERR_PLAN_LINE_LIMIT_EXCEEDED}: plan '{}' has {} lines in concise.md, exceeding tier limit of {}",
                    pid, concise_lines, max_plan_lines
                ));
            }
            let header_uniform = !issue_plan_ids.contains(pid);
            if !header_uniform {
                all_headers_uniform = false;
                violations.push(format!(
                    "{ERR_PLAN_HEADER_NON_UNIFORM}: plan '{}' has incomplete uniform headers",
                    pid
                ));
            }
            if node.implemented
                || node.maturity_stage.eq_ignore_ascii_case("COMPLETED")
                || node.maturity_stage.eq_ignore_ascii_case("IMPLEMENTATION_READY")
            {
                implemented_count += 1;
            }
            let status_label = if !node.maturity_stage.is_empty() {
                node.maturity_stage.clone()
            } else if node.implemented {
                "COMPLETED".to_string()
            } else {
                "PENDING".to_string()
            };
            nodes.push(PlanNodeMaturity {
                plan_id: pid.clone(),
                layer: node.layer,
                status: status_label,
                concise_lines,
                within_line_limit: node_within_lines,
                header_uniform,
            });
        }

        let impl_ratio = if integrated_plans > 0 {
            implemented_count as f64 / integrated_plans as f64
        } else {
            0.0
        };
        let mut score = 0.0_f64;
        if dag_valid {
            score += 0.30;
        }
        if all_headers_uniform {
            score += 0.25;
        }
        if within_plan_limit && all_within_lines {
            score += 0.25;
        }
        score += 0.20 * impl_ratio;
        let maturity_score = (score * 1000.0).round() / 1000.0;

        let maturity_grade = if !violations.is_empty() || !dag_valid {
            "BLOCKED".to_string()
        } else if maturity_score >= 0.90 {
            "PRODUCTION_READY".to_string()
        } else {
            "STAGED".to_string()
        };

        Ok(PlanIntegrationMaturityReport {
            target_plan_id: target_plan_id.to_string(),
            integrated_plans,
            max_integrated_plans,
            max_plan_lines,
            max_observed_lines,
            within_plan_limit,
            within_line_limit: all_within_lines,
            headers_uniform: all_headers_uniform,
            dag_valid,
            implemented_count,
            maturity_score,
            maturity_grade,
            nodes,
            violations,
        })
    }

    pub fn enforce_integration<P: AsRef<Path>>(
        plan_root: P,
        target_plan_id: &str,
        max_integrated_plans: u32,
        max_plan_lines: u32,
    ) -> Result<PlanIntegrationMaturityReport> {
        let report = Self::evaluate_integration(
            plan_root,
            target_plan_id,
            max_integrated_plans,
            max_plan_lines,
        )?;
        if !report.violations.is_empty() {
            bail!("{}", report.violations.join("; "));
        }
        Ok(report)
    }
}

/// Diagnostic entry for a single plan file with non-uniform or incomplete headers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanHeaderIssue {
    pub plan_id: String,
    pub file: String,
    pub missing_blocks: Vec<String>,
    pub incomplete_fields: Vec<String>,
    pub remediation_prompt: String,
}

/// Aggregate header uniformity evaluation report across a plan root.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanHeaderAuditReport {
    pub plan_root: String,
    pub total_plans: usize,
    pub non_uniform_plans: usize,
    pub uniform: bool,
    pub issues: Vec<PlanHeaderIssue>,
}

fn collect_plan_dirs(root: &Path) -> Result<Vec<PathBuf>> {
    let mut dirs = BTreeSet::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)
            .with_context(|| format!("reading directory {}", dir.display()))?
            .flatten()
        {
            let path = entry.path();
            if path.is_dir() {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if name == "templates" || name == "archive" || name == "scripts" {
                    continue;
                }
                stack.push(path);
            } else if matches!(
                path.file_name().and_then(|n| n.to_str()),
                Some("MANIFEST.yaml") | Some("concise.md") | Some("detailed.md")
            ) {
                if let Some(parent) = path.parent() {
                    if parent != root {
                        dirs.insert(parent.to_path_buf());
                    }
                }
            }
        }
    }
    Ok(dirs.into_iter().collect())
}

fn resolve_plan_id_for_dir(plan_dir: &Path) -> String {
    let manifest_path = plan_dir.join("MANIFEST.yaml");
    if let Ok(raw) = fs::read_to_string(&manifest_path) {
        if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&raw) {
            if let Some(id) = val.get("plan_id").and_then(|v| v.as_str()) {
                return id.to_string();
            }
        }
    }
    for doc in ["detailed.md", "concise.md"] {
        if let Ok(raw) = fs::read_to_string(plan_dir.join(doc)) {
            if let Some(Ok(val)) = extract_markdown_frontmatter(&raw) {
                if let Some(id) = val.get("plan_id").and_then(|v| v.as_str()) {
                    return id.to_string();
                }
            }
        }
    }
    plan_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown_plan")
        .to_string()
}

fn extract_markdown_frontmatter(raw: &str) -> Option<std::result::Result<serde_yaml::Value, String>> {
    let trimmed = raw.strip_prefix("---\n").or_else(|| raw.strip_prefix("---\r\n"))?;
    let end_idx = trimmed
        .find("\n---")
        .or_else(|| trimmed.find("\r\n---"))?;
    let yaml_slice = &trimmed[..end_idx];
    Some(serde_yaml::from_str::<serde_yaml::Value>(yaml_slice).map_err(|e| e.to_string()))
}

fn check_yaml_header_mapping(
    plan_id: &str,
    rel_file: &str,
    val: &serde_yaml::Value,
) -> Option<PlanHeaderIssue> {
    let mut missing_blocks = Vec::new();
    let mut incomplete_fields = Vec::new();

    match val.get("maturity") {
        Some(m) if m.is_mapping() => {
            for k in ["stage", "implementation_status", "test_coverage", "production_ready"] {
                if m.get(k).is_none() {
                    incomplete_fields.push(format!("maturity.{k}"));
                }
            }
        }
        _ => missing_blocks.push("maturity".to_string()),
    }

    match val.get("semantic_parity") {
        Some(sp) if sp.is_mapping() => {
            for k in ["composite_score", "vectors"] {
                if sp.get(k).is_none() {
                    incomplete_fields.push(format!("semantic_parity.{k}"));
                }
            }
        }
        _ => missing_blocks.push("semantic_parity".to_string()),
    }

    match val.get("autonomous_execution") {
        Some(ae) if ae.is_mapping() => {
            for k in [
                "orchestrator_agent",
                "execution_engine",
                "worktree_isolation",
                "max_healing_loops",
                "handoff_protocol",
                "anti_drift_gate",
            ] {
                if ae.get(k).is_none() {
                    incomplete_fields.push(format!("autonomous_execution.{k}"));
                }
            }
        }
        _ => missing_blocks.push("autonomous_execution".to_string()),
    }

    match val.get("plan_dag") {
        Some(pd) if pd.is_mapping() => {
            for k in ["layer", "predecessors", "successors", "emits"] {
                if pd.get(k).is_none() {
                    incomplete_fields.push(format!("plan_dag.{k}"));
                }
            }
        }
        _ => missing_blocks.push("plan_dag".to_string()),
    }

    if missing_blocks.is_empty() && incomplete_fields.is_empty() {
        return None;
    }

    let mut actions = Vec::new();
    if !missing_blocks.is_empty() {
        actions.push(format!(
            "add missing block(s) [{}]",
            missing_blocks.join(", ")
        ));
    }
    if !incomplete_fields.is_empty() {
        actions.push(format!(
            "populate missing field(s) [{}]",
            incomplete_fields.join(", ")
        ));
    }

    Some(PlanHeaderIssue {
        plan_id: plan_id.to_string(),
        file: rel_file.to_string(),
        missing_blocks,
        incomplete_fields,
        remediation_prompt: format!(
            "ACTION_REQUIRED: Update '{rel_file}' to {}; then run `python3 .nb/plan/scripts/build_plan_dag.py` and `percipience plan audit-headers`.",
            actions.join(" and ")
        ),
    })
}

fn collect_manifests(root: &Path) -> Result<Vec<PathBuf>> {
    let mut manifests = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)
            .with_context(|| format!("reading directory {}", dir.display()))?
            .flatten()
        {
            let path = entry.path();
            if path.is_dir() {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if name == "templates" || name == "archive" {
                    continue;
                }
                stack.push(path);
            } else if path.file_name().and_then(|n| n.to_str()) == Some("MANIFEST.yaml") {
                manifests.push(path);
            }
        }
    }
    manifests.sort();
    Ok(manifests)
}

fn parse_manifest(manifest_path: &Path) -> Result<PlanDagNode> {
    let raw = fs::read_to_string(manifest_path)
        .with_context(|| format!("reading manifest {}", manifest_path.display()))?;
    let value: serde_yaml::Value = serde_yaml::from_str(&raw)
        .with_context(|| format!("parsing manifest {}", manifest_path.display()))?;

    let plan_id = value
        .get("plan_id")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .with_context(|| {
            format!(
                "{ERR_PLAN_DAG_INVALID}: manifest {} has no plan_id",
                manifest_path.display()
            )
        })?;

    let plan_name = value
        .get("plan_name")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();

    let maturity_stage = value
        .get("maturity")
        .and_then(|m| m.get("stage"))
        .and_then(|s| s.as_str())
        .unwrap_or_default()
        .to_string();

    let production_ready = value
        .get("maturity")
        .and_then(|m| m.get("production_ready"))
        .and_then(|p| p.as_bool())
        .unwrap_or(false);

    let dag_value = value.get("plan_dag").with_context(|| {
        format!(
            "{ERR_PLAN_DAG_INVALID}: manifest {} has no plan_dag block (run .nb/plan/scripts/build_plan_dag.py)",
            manifest_path.display()
        )
    })?;

    let block: PlanDagBlock = serde_yaml::from_value(dag_value.clone()).with_context(|| {
        format!(
            "{ERR_PLAN_DAG_INVALID}: malformed plan_dag in {}",
            manifest_path.display()
        )
    })?;

    // Implementation status is the manifest's declared production readiness.
    // `maturity.stage` is recorded for display; the stage vocabulary is not
    // uniform across plans (`COMPLETED`, `active_draft`, `planned`, …), so the
    // boolean is the only stable signal.
    let implemented = production_ready;

    Ok(PlanDagNode {
        plan_id,
        plan_name,
        plan_dir: manifest_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default(),
        layer: block.layer,
        predecessors: block.predecessors,
        successors: block.successors,
        emits: block.emits,
        implemented,
        maturity_stage,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::TempDir;

    fn write_manifest(root: &Path, slug: &str, body: &str) {
        let dir = root.join(slug);
        fs::create_dir_all(&dir).unwrap();
        let mut file = File::create(dir.join("MANIFEST.yaml")).unwrap();
        file.write_all(body.as_bytes()).unwrap();
    }

    fn fixture() -> TempDir {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        write_manifest(
            root,
            "root",
            r#"
schema_version: "3.0.0"
plan_id: root
plan_name: Root Plan
maturity:
  stage: COMPLETED
  production_ready: true
plan_dag:
  layer: 0
  predecessors: []
  successors: [leaf]
  emits:
    capabilities: [cap_root]
    specs: [.nb/context/contracts/root.yaml]
"#,
        );
        write_manifest(
            root,
            "leaf",
            r#"
schema_version: "3.0.0"
plan_id: leaf
plan_name: Leaf Plan
maturity:
  stage: planned
  production_ready: false
plan_dag:
  layer: 1
  predecessors:
    - plan_id: root
  successors: []
  emits:
    capabilities: [cap_leaf]
    specs: []
"#,
        );
        tmp
    }

    #[test]
    fn discovers_and_validates_dag() {
        let tmp = fixture();
        let dag = PlanDagResolver::discover(tmp.path()).unwrap();
        assert_eq!(dag.len(), 2);
        assert!(dag.get("root").unwrap().implemented);
        assert!(!dag.get("leaf").unwrap().implemented);
        assert_eq!(dag.roots().len(), 1);
        assert_eq!(dag.leaves().len(), 1);
    }

    #[test]
    fn resolves_chain_predecessors_first() {
        let tmp = fixture();
        let dag = PlanDagResolver::discover(tmp.path()).unwrap();
        let chain = dag.resolve_chain("leaf").unwrap();
        assert_eq!(chain, vec!["root".to_string(), "leaf".to_string()]);
        let steps = dag.resolve_steps("leaf").unwrap();
        assert_eq!(steps.last().unwrap().role, StepRole::Target);
        assert_eq!(steps.first().unwrap().action(), "skip");
        assert_eq!(steps.last().unwrap().action(), "implement");
        let pending = dag.pending_steps("leaf").unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].plan_id, "leaf");
    }

    #[test]
    fn rejects_unknown_plan() {
        let tmp = fixture();
        let dag = PlanDagResolver::discover(tmp.path()).unwrap();
        let err = dag.resolve_chain("ghost").unwrap_err().to_string();
        assert!(err.contains(ERR_PLAN_DAG_UNKNOWN_PLAN));
    }

    #[test]
    fn rejects_asymmetric_edges() {
        let tmp = TempDir::new().unwrap();
        write_manifest(
            tmp.path(),
            "a",
            r#"
plan_id: a
maturity: { stage: COMPLETED, production_ready: true }
plan_dag:
  layer: 0
  predecessors: []
  successors: []
  emits: { capabilities: [], specs: [] }
"#,
        );
        write_manifest(
            tmp.path(),
            "b",
            r#"
plan_id: b
maturity: { stage: planned, production_ready: false }
plan_dag:
  layer: 1
  predecessors: [{ plan_id: a }]
  successors: []
  emits: { capabilities: [], specs: [] }
"#,
        );
        let err = PlanDagResolver::discover(tmp.path()).unwrap_err().to_string();
        assert!(err.contains(ERR_PLAN_DAG_INVALID));
    }

    #[test]
    fn rejects_layer_inversion() {
        let tmp = TempDir::new().unwrap();
        write_manifest(
            tmp.path(),
            "a",
            r#"
plan_id: a
maturity: { stage: COMPLETED, production_ready: true }
plan_dag:
  layer: 5
  predecessors: []
  successors: [b]
  emits: { capabilities: [], specs: [] }
"#,
        );
        write_manifest(
            tmp.path(),
            "b",
            r#"
plan_id: b
maturity: { stage: planned, production_ready: false }
plan_dag:
  layer: 2
  predecessors: [{ plan_id: a }]
  successors: []
  emits: { capabilities: [], specs: [] }
"#,
        );
        let err = PlanDagResolver::discover(tmp.path()).unwrap_err().to_string();
        assert!(err.contains(ERR_PLAN_DAG_INVALID));
    }

    #[test]
    fn ledger_round_trips() {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("ledger/plan_dag_ledger.json");
        let mut ledger = PlanDagLedger::load(&path).unwrap();
        assert!(ledger.entries.is_empty());
        ledger.record("leaf", "test", None);
        ledger.save(&path).unwrap();
        let reloaded = PlanDagLedger::load(&path).unwrap();
        assert!(reloaded.entries.contains_key("leaf"));
    }

    #[test]
    fn header_evaluator_flags_missing_blocks_and_passes_uniform_plans() {
        let tmp = TempDir::new().unwrap();
        let plan_dir = tmp.path().join("l1/sample-plan");
        fs::create_dir_all(&plan_dir).unwrap();
        fs::write(
            plan_dir.join("MANIFEST.yaml"),
            r#"
schema_version: "3.0.0"
plan_id: sample_plan
maturity:
  stage: IMPLEMENTATION_READY
  implementation_status: production_runtime
  test_coverage: 100
  production_ready: true
semantic_parity:
  composite_score: 0.99
  gate_status: PASSED
  vectors: {}
autonomous_execution:
  orchestrator_agent: agent_sequential_plan_orchestrator
  execution_engine: dynamic_dag
  worktree_isolation: true
  max_healing_loops: 3
  handoff_protocol: hmac_sha256_attested
  anti_drift_gate: true
plan_dag:
  layer: 0
  predecessors: []
  successors: []
  emits: { capabilities: [], specs: [] }
"#,
        )
        .unwrap();
        fs::write(
            plan_dir.join("detailed.md"),
            r#"---
plan_id: sample_plan
maturity:
  stage: IMPLEMENTATION_READY
  implementation_status: production_runtime
  test_coverage: 100
  production_ready: true
semantic_parity:
  composite_score: 0.99
  gate_status: PASSED
  vectors: {}
autonomous_execution:
  orchestrator_agent: agent_sequential_plan_orchestrator
  execution_engine: dynamic_dag
  worktree_isolation: true
  max_healing_loops: 3
  handoff_protocol: hmac_sha256_attested
  anti_drift_gate: true
---
# Sample
"#,
        )
        .unwrap();

        let report = PlanDagResolver::evaluate_headers(tmp.path()).unwrap();
        assert!(!report.uniform);
        assert_eq!(report.issues.len(), 1);
        assert_eq!(report.issues[0].missing_blocks, vec!["plan_dag".to_string()]);
        assert!(report.issues[0].remediation_prompt.contains("ACTION_REQUIRED"));

        let err = PlanDagResolver::enforce_uniform_headers(tmp.path())
            .unwrap_err()
            .to_string();
        assert!(err.contains(ERR_PLAN_HEADER_NON_UNIFORM));

        // Now add plan_dag to detailed.md and verify it passes
        fs::write(
            plan_dir.join("detailed.md"),
            r#"---
plan_id: sample_plan
maturity:
  stage: IMPLEMENTATION_READY
  implementation_status: production_runtime
  test_coverage: 100
  production_ready: true
semantic_parity:
  composite_score: 0.99
  gate_status: PASSED
  vectors: {}
autonomous_execution:
  orchestrator_agent: agent_sequential_plan_orchestrator
  execution_engine: dynamic_dag
  worktree_isolation: true
  max_healing_loops: 3
  handoff_protocol: hmac_sha256_attested
  anti_drift_gate: true
plan_dag:
  layer: 0
  predecessors: []
  successors: []
  emits: { capabilities: [], specs: [] }
---
# Sample
"#,
        )
        .unwrap();

        let ok = PlanDagResolver::enforce_uniform_headers(tmp.path()).unwrap();
        assert!(ok.uniform);
        assert!(ok.issues.is_empty());
    }

    #[test]
    fn free_tier_plan_restrictions_and_maturity_evaluator() {
        let tmp = tempfile::tempdir().unwrap();
        let make_plan = |dir: &str, id: &str, layer: u8, preds: &str, succs: &str, extra_lines: usize| {
            let pdir = tmp.path().join(dir);
            std::fs::create_dir_all(&pdir).unwrap();
            let mut body = format!(
                "---\nplan_id: {id}\nmaturity:\n  stage: COMPLETED\n  implementation_status: production_runtime\n  test_coverage: 100\n  production_ready: true\nsemantic_parity:\n  composite_score: 0.99\n  gate_status: PASSED\n  vectors: {{}}\nautonomous_execution:\n  orchestrator_agent: agent_sequential_plan_orchestrator\n  execution_engine: dynamic_dag\n  worktree_isolation: true\n  max_healing_loops: 3\n  handoff_protocol: hmac_sha256_attested\n  anti_drift_gate: true\nplan_dag:\n  layer: {layer}\n  predecessors: {preds}\n  successors: {succs}\n  emits: {{ capabilities: [], specs: [] }}\n---\n# {id}\n"
            );
            for idx in 0..extra_lines {
                body.push_str(&format!("line {idx}\n"));
            }
            std::fs::write(pdir.join("concise.md"), body).unwrap();
            std::fs::write(
                pdir.join("MANIFEST.yaml"),
                format!("plan_id: {id}\nlayer: l{layer}\nstatus: implemented\nmaturity:\n  stage: COMPLETED\n  implementation_status: production_runtime\n  test_coverage: 100\n  production_ready: true\nsemantic_parity:\n  composite_score: 0.99\n  gate_status: PASSED\n  vectors: {{}}\nautonomous_execution:\n  orchestrator_agent: agent_sequential_plan_orchestrator\n  execution_engine: dynamic_dag\n  worktree_isolation: true\n  max_healing_loops: 3\n  handoff_protocol: hmac_sha256_attested\n  anti_drift_gate: true\ndependencies:\n  requires: []\nplan_dag:\n  layer: {layer}\n  predecessors: {preds}\n  successors: {succs}\n  emits: {{ capabilities: [], specs: [] }}\n"),
            )
            .unwrap();
        };

        make_plan("p1", "plan_one", 0, "[]", "[plan_two]", 5);
        make_plan(
            "p2",
            "plan_two",
            1,
            "[{ plan_id: plan_one, consumes: { capabilities: [], specs: [] } }]",
            "[plan_three]",
            5,
        );
        make_plan(
            "p3",
            "plan_three",
            2,
            "[{ plan_id: plan_two, consumes: { capabilities: [], specs: [] } }]",
            "[]",
            140,
        );

        // Free tier allows 2 plans and <= 150 lines: plan_two passes!
        let ok = PlanIntegrationEvaluator::enforce_integration(tmp.path(), "plan_two", 2, 150).unwrap();
        assert_eq!(ok.integrated_plans, 2);
        assert_eq!(ok.maturity_grade, "PRODUCTION_READY");

        // plan_three requires 3 integrated plans AND > 150 lines: Free tier blocks both!
        let blocked =
            PlanIntegrationEvaluator::evaluate_integration(tmp.path(), "plan_three", 2, 150).unwrap();
        assert_eq!(blocked.maturity_grade, "BLOCKED");
        assert!(!blocked.within_plan_limit);
        assert!(!blocked.within_line_limit);
        assert!(PlanIntegrationEvaluator::enforce_integration(tmp.path(), "plan_three", 2, 150).is_err());

        // Team tier (6 plans, 600 lines) allows plan_three!
        let team_ok =
            PlanIntegrationEvaluator::enforce_integration(tmp.path(), "plan_three", 6, 600).unwrap();
        assert_eq!(team_ok.maturity_grade, "PRODUCTION_READY");
    }
}
