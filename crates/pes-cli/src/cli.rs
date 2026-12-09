use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "pes", version, about = "Personal Engineering System", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum Format {
    Text,
    Json,
}

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum PhaseArg {
    Fast,
    Full,
}

#[derive(Subcommand)]
pub enum Command {
    /// Generate a new project from a stack and profile
    Create(CreateArgs),
    /// Check a project against the PES standards
    Validate(ValidateArgs),
    /// Audit a scope (module, directory, file or category) without scanning everything
    Audit(AuditArgs),
    /// Show or apply standards updates for an existing project
    Update(UpdateArgs),
    /// Diagnose tools, configuration, CI and agent integration
    Doctor(DoctorArgs),
    /// Browse and verify the standards catalogue
    Standards(StandardsArgs),
    /// Show PES, profile, stack and plugin information
    Info(InfoArgs),
    /// Put an existing repository under PES (detects ecosystems; never touches application code)
    Adopt(AdoptArgs),
    /// Regenerate agent instruction files from the canonical sources
    Sync(SyncArgs),
    /// Recommended third-party skills (frontend design, Cloudflare security audit): list and install pinned versions
    Skills(SkillsArgs),
    /// Build task context: relevant files, contracts, tests and standards
    Context(ContextArgs),
    /// Pre-integration quality gate: full validation by stage plus diff review
    Gate(GateArgs),
    /// Lower the baseline to what still fails today (never raises it)
    Ratchet(RatchetArgs),
    /// Assemble a cache-friendly layered prompt (static, semi-static, dynamic, task)
    Prompt(PromptArgs),
    /// Architecture views: module graph, cycles, C4 overview
    Arch(ArchArgs),
    /// Work across several repositories: status, affected repos, cross-repo tasks, worktrees
    Workspace(WorkspaceArgs),
    /// Serve read-only PES tools over MCP (stdio) for agents that support it
    Mcp(McpArgs),
    /// Print a compact repository map (symbols, endpoints, components)
    Map(MapArgs),
    /// Token and cost metrics from recorded agent sessions
    Metrics(MetricsArgs),
    /// Turn a recurring correction into a proposed rule (continuous improvement)
    Learn(LearnArgs),
    /// Run the AI evaluation task set
    Eval(EvalArgs),
    /// Create a spec for a feature, bug, refactor, migration or technical debt item
    Spec(SpecArgs),
    /// Record an architecture decision (ADR)
    Adr(AdrArgs),
    /// Use a running web app: open, snapshot, click, fill, screenshot
    Ui(UiArgs),
    /// Run the user journeys in `flows/` and generate FEATURES.md from them
    Flow(FlowArgs),
}

#[derive(Args)]
pub struct CreateArgs {
    /// Stack id (e.g. dotnet-api, angular, dotnet-angular). Prompted if omitted in a terminal.
    #[arg(long)]
    pub stack: Option<String>,
    #[arg(long)]
    pub name: Option<String>,
    /// Profile id (default: the stack's default profile)
    #[arg(long)]
    pub profile: Option<String>,
    #[arg(long)]
    pub architecture: Option<String>,
    /// Comma-separated agents: claude,codex,cursor,copilot,opencode,generic
    #[arg(long, value_delimiter = ',', default_value = "claude,codex")]
    pub agents: Vec<String>,
    #[arg(long, default_value = "github-actions")]
    pub ci: String,
    #[arg(long, default_value = "standard")]
    pub quality: String,
    #[arg(long, default_value = "baseline")]
    pub security: String,
    /// Observability profile: development, production, high-performance, high-reliability
    #[arg(long, default_value = "development")]
    pub observability: String,
    /// Testing strategy note for the generated instructions (default: the profile's)
    #[arg(long)]
    pub testing: Option<String>,
    /// Target directory (default: ./<name>)
    #[arg(long)]
    pub dir: Option<PathBuf>,
    #[arg(long)]
    pub force: bool,
    /// Show what would be generated without writing
    #[arg(long)]
    pub dry_run: bool,
    /// Do not run the stack's post-generation setup (e.g. dependency install)
    #[arg(long)]
    pub no_setup: bool,
    /// After generating, run the stack's build/test commands and `validate`
    #[arg(long)]
    pub verify: bool,
    /// Never prompt; fail if required options are missing
    #[arg(long)]
    pub yes: bool,
}

#[derive(Args)]
pub struct ValidateArgs {
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
    /// fast: quick checks while developing; full: everything incl. build and tests
    #[arg(long, value_enum, default_value = "full")]
    pub phase: PhaseArg,
    #[arg(long)]
    pub scope: Option<String>,
    #[arg(long)]
    pub category: Option<String>,
    #[arg(long)]
    pub standard: Option<String>,
    /// Treat a missing tool as a failure instead of skipping its checks
    #[arg(long)]
    pub strict_tools: bool,
    #[arg(long, value_enum, default_value = "text")]
    pub format: Format,
    /// List every finding and every passed standard
    #[arg(long)]
    pub all: bool,
}

#[derive(Args)]
pub struct AuditArgs {
    /// File, directory or module path to audit
    pub scope: Option<String>,
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
    #[arg(long)]
    pub category: Option<String>,
    #[arg(long, value_enum, default_value = "text")]
    pub format: Format,
}

#[derive(Args)]
pub struct UpdateArgs {
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
    /// Apply the update (default: only show the impact)
    #[arg(long)]
    pub apply: bool,
    #[arg(long, value_enum, default_value = "text")]
    pub format: Format,
}

#[derive(Args)]
pub struct DoctorArgs {
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
}

#[derive(Args)]
pub struct StandardsArgs {
    #[command(subcommand)]
    pub action: StandardsAction,
}

#[derive(Subcommand)]
pub enum StandardsAction {
    /// List standards
    List {
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        level: Option<String>,
        /// Only standards active for the project at this path
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Show one standard in full
    Show { id: String },
    /// Verify catalogue integrity: schema, check coverage, and rule fixtures
    Verify,
}

#[derive(Args)]
pub struct InfoArgs {
    /// profiles | stacks | plugins | agents | packs (default: overview)
    pub topic: Option<String>,
}

#[derive(Args)]
pub struct SyncArgs {
    /// Overwrite instruction files that were not generated by PES
    #[arg(long)]
    pub force: bool,
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
    /// Only report differences; exit 1 if out of sync
    #[arg(long)]
    pub check: bool,
}

#[derive(Args)]
pub struct ContextArgs {
    /// Task description used to find relevant code
    pub task: String,
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
    /// Max files listed
    #[arg(long, default_value_t = 15)]
    pub limit: usize,
    #[arg(long, value_enum, default_value = "text")]
    pub format: Format,
}

#[derive(Args)]
pub struct MapArgs {
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
    /// Restrict to a sub-path
    #[arg(long)]
    pub scope: Option<String>,
    /// Approximate output budget in lines
    #[arg(long, default_value_t = 200)]
    pub max_lines: usize,
    #[arg(long, value_enum, default_value = "text")]
    pub format: Format,
}

#[derive(Args)]
pub struct MetricsArgs {
    #[command(subcommand)]
    pub action: MetricsAction,
}

#[derive(Subcommand)]
pub enum MetricsAction {
    /// Record one task's measured numbers
    Record {
        #[arg(long)]
        agent: String,
        #[arg(long)]
        task: String,
        #[arg(long)]
        input_tokens: Option<u64>,
        #[arg(long)]
        output_tokens: Option<u64>,
        #[arg(long)]
        cached_tokens: Option<u64>,
        /// Cost in USD as reported by the provider (never estimated by PES)
        #[arg(long)]
        cost_usd: Option<f64>,
        #[arg(long)]
        tool_calls: Option<u64>,
        #[arg(long)]
        retries: Option<u64>,
        #[arg(long)]
        duration_secs: Option<u64>,
        #[arg(long)]
        human_interventions: Option<u64>,
        #[arg(long)]
        accepted: Option<bool>,
        #[arg(long)]
        rework: Option<bool>,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
    /// Summarise recorded metrics per agent
    Report {
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
}

#[derive(Args)]
pub struct LearnArgs {
    /// What went wrong (the correction you had to make)
    pub problem: String,
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
}

#[derive(Args)]
pub struct EvalArgs {
    #[command(subcommand)]
    pub action: EvalAction,
}

#[derive(Subcommand)]
pub enum EvalAction {
    /// List reference tasks
    List,
    /// Prepare a workspace for a task and print the prompt for any agent
    Prepare {
        id: String,
        #[arg(long)]
        dir: PathBuf,
    },
    /// Score the workspace after an agent attempted the task
    Score {
        id: String,
        #[arg(long)]
        dir: PathBuf,
    },
}

#[derive(Args)]
pub struct SpecArgs {
    /// feature | bug | refactor | architecture | migration | debt
    pub kind: String,
    pub title: String,
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
}

#[derive(Args)]
pub struct AdrArgs {
    pub title: String,
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
}

#[derive(Args)]
pub struct AdoptArgs {
    /// Repository to adopt (default: current directory)
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
    /// Project name (default: directory name)
    #[arg(long)]
    pub name: Option<String>,
    #[arg(long)]
    pub profile: Option<String>,
    #[arg(long, value_delimiter = ',', default_value = "claude,codex")]
    pub agents: Vec<String>,
    #[arg(long, default_value = "github-actions")]
    pub ci: String,
    #[arg(long, default_value = "development")]
    pub observability: String,
    /// Force an ecosystem as `plugin` or `plugin:dir` (repeatable) when detection cannot find it
    #[arg(long = "ecosystem")]
    pub ecosystems: Vec<String>,
    /// Record an exception for every standard that currently fails, so existing debt is
    /// tracked and new violations are blocked
    #[arg(long)]
    pub baseline: bool,
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Args)]
pub struct RatchetArgs {
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
    /// Show what would change without writing
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Args)]
pub struct GateArgs {
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
    /// Git ref the change is compared against for diff review
    #[arg(long, default_value = "HEAD")]
    pub base: String,
    /// Diff size (changed lines) above which a split is recommended
    #[arg(long, default_value_t = 600)]
    pub max_diff_lines: usize,
    /// Treat diff-review notes as failures
    #[arg(long)]
    pub strict_review: bool,
    #[arg(long)]
    pub skip_diff: bool,
    /// Treat a missing tool as a failure instead of skipping its checks
    #[arg(long)]
    pub strict_tools: bool,
}

#[derive(Args)]
pub struct PromptArgs {
    /// Task description (omit for the stable layers only)
    pub task: Option<String>,
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
    /// static | semistatic | dynamic | task | all
    #[arg(long, default_value = "all")]
    pub layer: String,
    /// Print only layer sizes (bytes/lines) and the prefix hash
    #[arg(long)]
    pub summary: bool,
    /// Compare the stable prefix with the last recorded one and record the new hash
    #[arg(long)]
    pub check_prefix: bool,
}

#[derive(Args)]
pub struct ArchArgs {
    #[command(subcommand)]
    pub action: ArchAction,
}

#[derive(Subcommand)]
pub enum ArchAction {
    /// Module dependency graph (Mermaid) with dependency-cycle detection
    Graph {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        scope: Option<String>,
        /// Directory segments that define a module
        #[arg(long, default_value_t = 3)]
        depth: usize,
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
        /// Exit 1 when a dependency cycle exists
        #[arg(long)]
        fail_on_cycle: bool,
    },
    /// C4 container overview, API contracts and module graph as Markdown
    C4 {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Write docs/architecture/overview.md instead of printing
        #[arg(long)]
        write: bool,
        #[arg(long, default_value_t = 3)]
        depth: usize,
    },
}

#[derive(Args)]
pub struct WorkspaceArgs {
    #[command(subcommand)]
    pub action: WorkspaceAction,
}

#[derive(Subcommand)]
pub enum WorkspaceAction {
    /// Create pes-workspace.toml from the repositories found one level below this directory
    Init {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        name: Option<String>,
    },
    /// Branch, dirty state and PES adoption of every repository
    Status {
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
    /// Repositories affected when the given ones change (dependents included), in work order
    Affected {
        repos: Vec<String>,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
    /// Plan a task across repositories: order, contracts, optional branches and git worktrees
    Task {
        title: String,
        /// Directly affected repositories (comma-separated)
        #[arg(long, value_delimiter = ',')]
        repos: Vec<String>,
        /// Do not add repositories that depend on the named ones
        #[arg(long)]
        no_dependents: bool,
        /// Branch name to use for the task (no branching model is imposed)
        #[arg(long)]
        branch: Option<String>,
        /// Create one git worktree per repository on --branch under .worktrees/
        #[arg(long)]
        worktrees: bool,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
    /// Validate every PES repository in dependency order
    Validate {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long, value_enum, default_value = "fast")]
        phase: PhaseArg,
    },
}

#[derive(Args)]
pub struct McpArgs {}

#[derive(Args)]
pub struct SkillsArgs {
    #[command(subcommand)]
    pub action: SkillsAction,
}

#[derive(Subcommand)]
pub enum SkillsAction {
    /// Third-party skills PES recommends for the project, with install status
    List {
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
    /// Fetch the pinned third-party skills for the project's ecosystems (needs git and network)
    Install {
        /// Only this skill id (default: every applicable skill)
        id: Option<String>,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Replace a skill directory that PES did not install
        #[arg(long)]
        force: bool,
    },
}

#[derive(Args)]
pub struct UiArgs {
    #[command(subcommand)]
    pub action: UiAction,
}

#[derive(Subcommand)]
pub enum UiAction {
    /// Open a running app in a headless browser (starts the browser if needed)
    Open { url: String },
    /// List what is on screen, one line per element, with refs such as e3
    Snapshot,
    /// Click an element by ref or visible name
    Click { target: String },
    /// Replace the content of a field found by ref or label
    Fill {
        target: String,
        text: String,
        /// Press Enter after typing
        #[arg(long)]
        enter: bool,
    },
    /// Wait until the page shows a text; fails if it never does
    Expect { text: String },
    /// Save a PNG of the current screen as proof
    Screenshot { file: PathBuf },
    /// Print script errors since the page was opened; fails if there are any
    Errors,
    /// Close the browser
    Close,
}

#[derive(Args)]
pub struct FlowArgs {
    #[command(subcommand)]
    pub action: FlowAction,
}

#[derive(Subcommand)]
pub enum FlowAction {
    /// Run the flows against the running app
    Run {
        /// Only flows whose name contains this
        filter: Option<String>,
        /// Base URL of the app (default: the content of flows/base.url)
        #[arg(long)]
        base: Option<String>,
        #[arg(long, default_value = ".")]
        path: std::path::PathBuf,
    },
    /// Write FEATURES.md from the flows
    Map {
        /// Fail instead of writing when FEATURES.md is out of date
        #[arg(long)]
        check: bool,
        #[arg(long, default_value = ".")]
        path: std::path::PathBuf,
    },
}
