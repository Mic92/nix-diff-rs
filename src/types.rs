use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// A wrapper around derivation paths that sorts by derivation name instead of full path
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DerivationPath(pub Vec<u8>);

impl DerivationPath {
    /// Extract the derivation name from a store path
    /// e.g., "/nix/store/hash-name.drv" -> "name.drv"
    fn get_name(&self) -> &[u8] {
        let path = &self.0;
        // Find the last '/' to get the filename
        if let Some(last_slash) = path.iter().rposition(|&b| b == b'/') {
            let filename = &path[last_slash + 1..];
            // Find the first '-' after the hash to get the name
            if let Some(dash_pos) = filename.iter().position(|&b| b == b'-') {
                return &filename[dash_pos + 1..];
            }
        }
        // Fallback to the full path if parsing fails
        path
    }
}

impl PartialOrd for DerivationPath {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DerivationPath {
    fn cmp(&self, other: &Self) -> Ordering {
        // First compare by name
        match self.get_name().cmp(other.get_name()) {
            Ordering::Equal => {
                // If names are equal, compare by full path to ensure determinism
                self.0.cmp(&other.0)
            }
            other => other,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Derivation {
    pub outputs: BTreeMap<Vec<u8>, Output>,
    pub input_sources: BTreeSet<Vec<u8>>,
    pub input_derivations: BTreeMap<Vec<u8>, BTreeSet<Vec<u8>>>,
    pub platform: Vec<u8>,
    pub builder: Vec<u8>,
    pub args: Vec<Vec<u8>>,
    pub env: BTreeMap<Vec<u8>, Vec<u8>>,
    /// Attributes of a derivation with `__structuredAttrs = true`. They are
    /// stored in the `__json` env var of the .drv file, not in `env`. Empty
    /// for a derivation without structured attributes.
    pub structured_attrs: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub path: Vec<u8>,
    pub hash_algorithm: Option<Vec<u8>>,
    pub hash: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DerivationDiff {
    pub original: Derivation,
    pub new: Derivation,
    pub outputs: OutputsDiff,
    pub platform: Option<StringDiff>,
    pub builder: Option<StringDiff>,
    pub args: Option<ArgumentsDiff>,
    pub sources: Option<SourcesDiff>,
    pub inputs: Option<InputsDiff>,
    pub env: Option<EnvironmentDiff>,
    pub structured_attrs: Option<EnvironmentDiff>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OutputsDiff {
    Identical,
    /// The derivation pair was already compared earlier in the tree
    /// (cycle detection). Rendered as "(already compared above)".
    AlreadyCompared,
    Changed(Vec<OutputDiff>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutputDiff {
    pub name: Vec<u8>,
    pub diff: OutputDetailDiff,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OutputDetailDiff {
    Added(Output),
    Removed(Output),
    Changed {
        old: Output,
        new: Box<Output>,
        path: Option<StringDiff>,
        hash_algo: Option<StringDiff>,
        hash: Option<StringDiff>,
    },
}

pub type ArgumentsDiff = Vec<ArgumentDiff>;

#[derive(Debug, Clone, PartialEq)]
pub struct ArgumentDiff {
    pub index: usize,
    pub diff: StringDiff,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SourcesDiff {
    pub added: BTreeSet<Vec<u8>>,
    pub removed: BTreeSet<Vec<u8>>,
    pub common: Vec<SourceDiff>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SourceDiff {
    pub path: Vec<u8>,
    pub diff: TextDiff,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InputsDiff {
    pub added: BTreeSet<DerivationPath>,
    pub removed: BTreeSet<DerivationPath>,
    pub changed: Vec<InputDiff>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InputDiff {
    pub path: Vec<u8>,
    pub outputs: Option<OutputSetDiff>,
    pub derivation: Option<Box<DerivationDiff>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutputSetDiff {
    pub added: BTreeSet<Vec<u8>>,
    pub removed: BTreeSet<Vec<u8>>,
}

pub type EnvironmentDiff = BTreeMap<Vec<u8>, Option<EnvVarDiff>>;

#[derive(Debug, Clone, PartialEq)]
pub enum EnvVarDiff {
    Added(Vec<u8>),
    Removed(Vec<u8>),
    Changed(StringDiff),
}

#[derive(Debug, Clone, PartialEq)]
pub struct StringDiff {
    pub old: Vec<u8>,
    pub new: Vec<u8>,
}

/// A textual diff. We store the raw old/new content rather than a
/// pre-computed list of lines so the renderer can choose how to present
/// it (plain line diff or delta-style inline word highlighting).
#[derive(Debug, Clone, PartialEq)]
pub enum TextDiff {
    Binary,
    Text { old: Vec<u8>, new: Vec<u8> },
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ColorMode {
    Always,
    #[default]
    Auto,
    Never,
}

/// Options controlling what gets rendered.
///
/// By default we hide changes that are purely mechanical consequences of
/// *other* changes (output store paths, env vars mirroring outputs). This
/// keeps the diff focused on what the user actually changed. `verbose`
/// restores the full firehose.
#[derive(Debug, Clone)]
pub struct RenderOptions {
    pub color_mode: ColorMode,
    pub context_lines: usize,
    /// Show output path changes and output-mirroring env vars.
    pub verbose: bool,
    /// Maximum entries to show in added/removed input lists before summarizing.
    pub input_list_limit: usize,
    /// Maximum recursion depth into input derivations. `None` = unlimited.
    pub max_depth: Option<usize>,
    /// Highlight changed words within changed lines (delta-style).
    /// Automatically disabled when color is off since it relies on
    /// reverse-video escapes.
    pub inline_highlight: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            color_mode: ColorMode::Auto,
            context_lines: 3,
            verbose: false,
            input_list_limit: 10,
            max_depth: None,
            inline_highlight: true,
        }
    }
}
