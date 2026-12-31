//! Obstruction-Aware Decision Verifier & Sheaf-Descent Acceptance Boundary.
//!
//! Native Rust implementation of the Kai acceptance boundary (`HIP-1519`, `HIP-1518` §1.7/§4.3/§4.4)
//! over Satori and Zoo open-network witness artifacts (`ZIP-0903..0909`, specifically `ZIP-0906`
//! local-to-global sheaf descent):
//!
//! 1. **6-Verdict Epistemic Classification (`EpistemicVerdict`)**:
//!    `FormallyVerified`, `EmpiricallySupported`, `Unverified`, `Contradicted`,
//!    `OutsideFormalModel`, `RequiresHumanReview`.
//!    Neural plausibility is **never** promoted to `FormallyVerified` without an independent
//!    Lean 4, Z3, Cubical Agda, or Rocq proof receipt hash pinned to the active `TrustRoot`
//!    and passing a strict zero-axiom / zero-`sorry` check.
//! 2. **Sheaf-Descent Evidence Gluing Checker (`ZIP-0906` / `HIP-1519` §2.2)**:
//!    Verifies local patch witnesses across a distributed `HornCover`, checks pairwise
//!    restriction agreement on every overlap $U_{ij} = U_i \times_U U_j$, optionally verifies
//!    explicit overlap compatibility ($c_{ij}$) and triple-overlap cocycle coherence
//!    ($\alpha_{ijk}: c_{jk} \circ c_{ij} \simeq c_{ik}$), and fails closed with an explicit
//!    `sheaf_overlap_obstruction` / `sheaf_cocycle_obstruction` verdict while preserving
//!    contributor attribution (`ZIP-0903` honest dissent).
//! 3. **Verifier-Evolution Trust Boundary (`HIP-1519` / `HIP-1518` §4.3)**:
//!    Rejects any self-proposed update that mutates acceptance criteria or the active trust root
//!    without an explicit monotonic versioned trust-root increment, all mandatory evolution gates,
//!    and cryptographically bound human steward authorization token(s).

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Canonical obstruction kind identifier emitted when pairwise sheaf overlaps disagree.
pub const SHEAF_OVERLAP_OBSTRUCTION: &str = "sheaf_overlap_obstruction";
/// Canonical obstruction kind identifier emitted when triple-overlap cocycle coherence fails.
pub const SHEAF_COCYCLE_OBSTRUCTION: &str = "sheaf_cocycle_obstruction";
/// Canonical obstruction kind identifier emitted when required cover patches are missing.
pub const SHEAF_INCOMPLETE_COVER: &str = "sheaf_incomplete_cover";
/// Canonical obstruction kind identifier emitted when a local patch is unverified or invalid.
pub const SHEAF_UNVERIFIED_LOCAL_PATCH: &str = "sheaf_unverified_local_patch";
/// Canonical obstruction kind identifier emitted when an explicit compatibility witness is missing.
pub const SHEAF_MISSING_COMPATIBILITY: &str = "sheaf_missing_compatibility";
/// Canonical obstruction kind identifier emitted when an explicit triple cocycle witness is missing.
pub const SHEAF_MISSING_COCYCLE: &str = "sheaf_missing_cocycle";
/// Reserved Kai abstention option for witness acceptance decision payloads.
pub const KAI_WITNESS_ABSTAIN_OPTION: &str = "__kai_abstain__";

/// Six-verdict epistemic classification enforced at the Kai acceptance boundary (`HIP-1518` §4.4, `HIP-1519`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EpistemicVerdict {
    /// Independent proof-kernel receipt passes under pinned trust root with zero unapproved axioms.
    FormallyVerified,
    /// Pre-registered sealed-holdout benchmark passes paired significance and replication.
    /// Strictly empirical; never labeled formally proven.
    EmpiricallySupported,
    /// Missing kernel receipt, neural-only plausibility, incomplete replication, or open obligations.
    Unverified,
    /// Refuted by counterexample, obstruction (`OBS-01..08`), sheaf overlap disagreement, or failed replication.
    Contradicted,
    /// Claim touches an unformalized domain or unverified TCB assumptions.
    OutsideFormalModel,
    /// High-impact change, trust-root update, Nio ask-human policy, or Kai abstention/uncertainty.
    RequiresHumanReview,
}

impl EpistemicVerdict {
    /// Returns true only when formal proof promotion is permitted.
    pub fn allows_formal_promotion(self) -> bool {
        matches!(self, Self::FormallyVerified)
    }

    /// Returns true when empirical-track promotion is permitted.
    pub fn allows_empirical_promotion(self) -> bool {
        matches!(self, Self::FormallyVerified | Self::EmpiricallySupported)
    }

    /// Returns true when the verdict blocks automatic promotion.
    pub fn is_blocking(self) -> bool {
        !self.allows_empirical_promotion()
    }
}

/// Supported independent formal verification kernels (`HIP-1519` §1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProofKernel {
    Lean4,
    Z3,
    CubicalAgda,
    Rocq,
}

impl ProofKernel {
    /// Canonical prover identifier used in `hanzo-witness-receipt-v1` signing preimages.
    pub fn prover_id(self) -> &'static str {
        match self {
            Self::Lean4 => "lean4",
            Self::Z3 => "z3",
            Self::CubicalAgda => "cubical-agda",
            Self::Rocq => "rocq",
        }
    }
}

/// Canonical eight-class obstruction taxonomy (`HIP-1518` §1.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ObstructionCode {
    #[serde(rename = "OBS-01")]
    Obs01InformationLoss,
    #[serde(rename = "OBS-02")]
    Obs02NonInjectivity,
    #[serde(rename = "OBS-03")]
    Obs03AlgebraicDegeneracy,
    #[serde(rename = "OBS-04")]
    Obs04TopologicalObstruction,
    #[serde(rename = "OBS-05")]
    Obs05IncompatibleSemanticConstraints,
    #[serde(rename = "OBS-06")]
    Obs06InsufficientWitnesses,
    #[serde(rename = "OBS-07")]
    Obs07ComputationalIntractability,
    #[serde(rename = "OBS-08")]
    Obs08Undecidability,
}

impl ObstructionCode {
    /// Returns the canonical `OBS-01`..`OBS-08` identifier.
    pub fn code(self) -> &'static str {
        match self {
            Self::Obs01InformationLoss => "OBS-01",
            Self::Obs02NonInjectivity => "OBS-02",
            Self::Obs03AlgebraicDegeneracy => "OBS-03",
            Self::Obs04TopologicalObstruction => "OBS-04",
            Self::Obs05IncompatibleSemanticConstraints => "OBS-05",
            Self::Obs06InsufficientWitnesses => "OBS-06",
            Self::Obs07ComputationalIntractability => "OBS-07",
            Self::Obs08Undecidability => "OBS-08",
        }
    }
}

/// Deterministic Nio guard verdict composed above Kai (`v_eff = v_det ⊔ v_kai`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NioVerdict {
    #[default]
    Allow,
    AskHuman,
    Deny,
}

/// Contribution class for canonical `hanzo-witness-receipt-v1` payloads (`HIP-1519` §2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContributionKind {
    PartialWitness,
    OverlapCompatibility,
    CocycleCoherence,
    GlobalFiller,
    GluingObstruction,
    Counterexample,
    ProofOptimization,
}

impl ContributionKind {
    /// Canonical lowercase snake_case string used in `hanzo-witness-receipt-v1`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PartialWitness => "partial_witness",
            Self::OverlapCompatibility => "overlap_compatibility",
            Self::CocycleCoherence => "cocycle_coherence",
            Self::GlobalFiller => "global_filler",
            Self::GluingObstruction => "gluing_obstruction",
            Self::Counterexample => "counterexample",
            Self::ProofOptimization => "proof_optimization",
        }
    }
}

/// Versioned trust root pinning formal kernels, approved axioms, policy bundle, and human stewards.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustRoot {
    /// Strictly monotonically increasing trust-root version.
    pub version: u64,
    /// 64-hex lowercase SHA-256 digest of the canonical trust-root specification.
    pub root_sha256: String,
    /// 64-hex lowercase SHA-256 digest of the active Kai/Nio policy bundle.
    pub policy_bundle_sha256: String,
    /// Pinned prover kernel versions (e.g. `Lean4 -> "4.16.0"`, `Z3 -> "4.13.4"`).
    pub pinned_kernels: BTreeMap<ProofKernel, String>,
    /// Explicitly approved axioms (empty by default for strict zero-axiom enforcement).
    pub approved_axioms: BTreeSet<String>,
    /// Authorized human steward principals (e.g. `did:hanzo:steward:alice`).
    pub authorized_stewards: BTreeSet<String>,
    /// Minimum distinct steward authorizations required to evolve this trust root (`>= 1`).
    pub min_human_approvals: usize,
}

impl TrustRoot {
    /// Constructs a default strict zero-axiom trust root pinned to Lean 4, Z3, Cubical Agda, and Rocq.
    pub fn strict_default(stewards: impl IntoIterator<Item = String>, min_human_approvals: usize) -> Self {
        let mut pinned_kernels = BTreeMap::new();
        pinned_kernels.insert(ProofKernel::Lean4, "4.16.0".to_string());
        pinned_kernels.insert(ProofKernel::Z3, "4.13.4".to_string());
        pinned_kernels.insert(ProofKernel::CubicalAgda, "2.7.0".to_string());
        pinned_kernels.insert(ProofKernel::Rocq, "9.0.0".to_string());

        let authorized_stewards: BTreeSet<String> = stewards.into_iter().collect();
        let policy_bundle_sha256 = sha256_hex(b"hanzo.kai.acceptance_policy.v1");
        let mut root = Self {
            version: 1,
            root_sha256: String::new(),
            policy_bundle_sha256,
            pinned_kernels,
            approved_axioms: BTreeSet::new(),
            authorized_stewards,
            min_human_approvals,
        };
        root.root_sha256 = root.compute_canonical_digest();
        root
    }

    /// Computes a deterministic SHA-256 digest over the trust-root fields (excluding `root_sha256`).
    pub fn compute_canonical_digest(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(b"hanzo-kai-trust-root-v1\n");
        hasher.update(self.version.to_string().as_bytes());
        hasher.update(b"\n");
        hasher.update(self.policy_bundle_sha256.as_bytes());
        hasher.update(b"\n");
        for (kernel, version) in &self.pinned_kernels {
            hasher.update(kernel.prover_id().as_bytes());
            hasher.update(b"@");
            hasher.update(version.as_bytes());
            hasher.update(b"\n");
        }
        for axiom in &self.approved_axioms {
            hasher.update(b"axiom:");
            hasher.update(axiom.as_bytes());
            hasher.update(b"\n");
        }
        for steward in &self.authorized_stewards {
            hasher.update(b"steward:");
            hasher.update(steward.as_bytes());
            hasher.update(b"\n");
        }
        hasher.update(self.min_human_approvals.to_string().as_bytes());
        hex_lower(&hasher.finalize())
    }
}

/// Independent machine-checked proof-kernel receipt (`HIP-1519` §1.3 & §2.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofKernelReceipt {
    pub receipt_id: String,
    pub horn_id: String,
    pub prover: ProofKernel,
    pub prover_version: String,
    /// 64-hex lowercase SHA-256 hash of the machine-checked proof receipt / artifact.
    pub proof_receipt_hash: String,
    /// 64-hex lowercase SHA-256 hash of the formal statement checked by the kernel.
    pub formal_statement_sha256: String,
    /// 64-hex lowercase SHA-256 hash of the assumptions manifest.
    pub assumptions_sha256: String,
    /// True iff the independent proof kernel exited with verified status.
    pub kernel_verified: bool,
    /// True iff the kernel refuted or disproved the claim.
    pub kernel_refuted: bool,
    /// Axioms introduced or relied upon by the proof artifact (must be empty or subset of approved).
    pub axioms_used: Vec<String>,
    /// Number of unfinished proof holes (`sorry`, `admit`, `postulate`, `axiom` escapes).
    pub sorry_or_admit_count: u32,
    /// Upstream dependency IDs that have been retracted on the Science Ledger.
    pub retracted_dependencies: Vec<String>,
}

/// Reasons a proof-kernel receipt failed formal verification checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormalReceiptRejection {
    KernelRefuted,
    KernelNotVerified,
    InvalidProofReceiptHash,
    InvalidFormalStatementHash,
    InvalidAssumptionsHash,
    UnpinnedOrMismatchedKernel {
        prover: ProofKernel,
        got: String,
        expected: Option<String>,
    },
    UnapprovedAxioms(Vec<String>),
    ContainsSorryOrAdmit(u32),
    RetractedDependencies(Vec<String>),
}

impl fmt::Display for FormalReceiptRejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KernelRefuted => write!(f, "proof kernel refuted claim"),
            Self::KernelNotVerified => write!(f, "proof kernel did not confirm verification"),
            Self::InvalidProofReceiptHash => {
                write!(f, "proof_receipt_hash is not a valid 64-char lowercase SHA-256 hex digest")
            }
            Self::InvalidFormalStatementHash => {
                write!(f, "formal_statement_sha256 is not a valid 64-char lowercase SHA-256 hex digest")
            }
            Self::InvalidAssumptionsHash => {
                write!(f, "assumptions_sha256 is not a valid 64-char lowercase SHA-256 hex digest")
            }
            Self::UnpinnedOrMismatchedKernel { prover, got, expected } => write!(
                f,
                "prover {}@{} does not match pinned trust-root version {:?}",
                prover.prover_id(),
                got,
                expected
            ),
            Self::UnapprovedAxioms(axioms) => {
                write!(f, "proof relies on unapproved axioms: {}", axioms.join(", "))
            }
            Self::ContainsSorryOrAdmit(n) => {
                write!(f, "proof contains {n} unfinished sorry/admit hole(s)")
            }
            Self::RetractedDependencies(deps) => {
                write!(f, "proof depends on retracted artifact(s): {}", deps.join(", "))
            }
        }
    }
}

impl ProofKernelReceipt {
    /// Validates this proof receipt against the pinned `TrustRoot` for `FormallyVerified` eligibility.
    pub fn validate(&self, trust_root: &TrustRoot) -> Result<(), FormalReceiptRejection> {
        if self.kernel_refuted {
            return Err(FormalReceiptRejection::KernelRefuted);
        }
        if !self.retracted_dependencies.is_empty() {
            return Err(FormalReceiptRejection::RetractedDependencies(
                self.retracted_dependencies.clone(),
            ));
        }
        if !self.kernel_verified {
            return Err(FormalReceiptRejection::KernelNotVerified);
        }
        if !is_valid_sha256_hex(&self.proof_receipt_hash) {
            return Err(FormalReceiptRejection::InvalidProofReceiptHash);
        }
        if !is_valid_sha256_hex(&self.formal_statement_sha256) {
            return Err(FormalReceiptRejection::InvalidFormalStatementHash);
        }
        if !is_valid_sha256_hex(&self.assumptions_sha256) {
            return Err(FormalReceiptRejection::InvalidAssumptionsHash);
        }
        match trust_root.pinned_kernels.get(&self.prover) {
            Some(expected) if expected == &self.prover_version => {}
            expected => {
                return Err(FormalReceiptRejection::UnpinnedOrMismatchedKernel {
                    prover: self.prover,
                    got: self.prover_version.clone(),
                    expected: expected.cloned(),
                });
            }
        }
        if self.sorry_or_admit_count > 0 {
            return Err(FormalReceiptRejection::ContainsSorryOrAdmit(
                self.sorry_or_admit_count,
            ));
        }
        let unapproved: Vec<String> = self
            .axioms_used
            .iter()
            .filter(|ax| !trust_root.approved_axioms.contains(*ax))
            .cloned()
            .collect();
        if !unapproved.is_empty() {
            return Err(FormalReceiptRejection::UnapprovedAxioms(unapproved));
        }
        Ok(())
    }
}

/// Empirical benchmark receipt (`HIP-0311`, `HIP-1519` §3–§4).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmpiricalReceipt {
    pub science_ledger_receipt_id: String,
    pub pre_registration_id: String,
    pub artifact_sha256: String,
    pub sealed_holdout: bool,
    pub paired_significance_passed: bool,
    pub p_value: f64,
    pub max_p_value: f64,
    /// Required per `HIP-0311` (`no_dflash = true` or matched DFlash in paired evals).
    pub no_dflash_matched: bool,
    pub replicated: bool,
    pub replication_failed: bool,
    /// Absolute retention regression percentage (`<= 0.5%` required per `HIP-1519` §3.5).
    pub retention_regression_pct: f64,
}

impl EmpiricalReceipt {
    /// Returns true iff this empirical receipt satisfies sealed-holdout support criteria.
    pub fn is_empirically_supported(&self) -> bool {
        !self.science_ledger_receipt_id.trim().is_empty()
            && !self.pre_registration_id.trim().is_empty()
            && is_valid_sha256_hex(&self.artifact_sha256)
            && self.sealed_holdout
            && self.paired_significance_passed
            && self.p_value.is_finite()
            && self.max_p_value.is_finite()
            && self.p_value <= self.max_p_value
            && self.no_dflash_matched
            && self.replicated
            && !self.replication_failed
            && self.retention_regression_pct.is_finite()
            && self.retention_regression_pct <= 0.5
    }
}

/// Non-authoritative neural decision signal from Kai (`POST /v1/decisions`).
///
/// A neural signal may tighten an acceptance decision (deferring to `RequiresHumanReview` on
/// abstention or insufficient margin), but can **never** promote a claim to `FormallyVerified`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NeuralSignal {
    pub model_id: String,
    /// Top-choice neural plausibility in `[0.0, 1.0]`.
    pub plausibility: f64,
    /// Decision margin `P_(1) - P_(2)` in `[0.0, 1.0]`.
    pub margin: f64,
    /// True if Kai selected `__kai_abstain__` or explicitly deferred.
    pub abstained: bool,
    /// Minimum margin required to avoid escalating to human review.
    pub min_margin_threshold: f64,
}

impl NeuralSignal {
    /// Returns true if the neural signal calls for human review due to abstention or low margin.
    pub fn triggers_human_review(&self) -> bool {
        self.abstained
            || !self.margin.is_finite()
            || !self.min_margin_threshold.is_finite()
            || self.margin < self.min_margin_threshold
    }
}

/// Local patch witness produced by an open-network contributor for a `HornCover` (`ZIP-0906`, `HIP-1519` §2.2–§2.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartialWitness {
    pub receipt_id: String,
    pub horn_id: String,
    pub cover_patch_id: String,
    /// Contributor node identifier (e.g. `node-<16hex>` or `did:zoo:researcher:...`).
    pub contributor_id: String,
    pub prover: ProofKernel,
    pub prover_version: String,
    pub artifact_sha256: String,
    pub assumptions_sha256: String,
    pub parent_receipts_merkle_root: String,
    pub local_verified: bool,
    pub axioms_used: Vec<String>,
    pub sorry_or_admit_count: u32,
    /// Canonical boundary restriction values/digests on each overlap interface key $U_{ij}$.
    pub boundary_restrictions: BTreeMap<String, String>,
}

impl PartialWitness {
    /// Builds the canonical 10-line LF-delimited `hanzo-witness-receipt-v1` signing preimage (`HIP-1519` §2.3).
    pub fn canonical_signing_preimage(&self) -> String {
        format!(
            "hanzo-witness-receipt-v1\n{}\n{}\n{}\n{}\n{}\n{}@{}\n{}\n{}\n{}",
            self.receipt_id,
            self.horn_id,
            self.cover_patch_id,
            ContributionKind::PartialWitness.as_str(),
            self.artifact_sha256,
            self.prover.prover_id(),
            self.prover_version,
            self.assumptions_sha256,
            self.parent_receipts_merkle_root,
            self.contributor_id
        )
    }

    /// Computes the lowercase hex SHA-256 digest of the canonical 10-line signing preimage.
    pub fn preimage_sha256(&self) -> String {
        sha256_hex(self.canonical_signing_preimage().as_bytes())
    }
}

/// Explicit pairwise overlap compatibility certificate $c_{ij}: w_i|_{U_{ij}} \simeq w_j|_{U_{ij}}$ (`HIP-1519` §2.2.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverlapCompatibility {
    pub patch_a: String,
    pub patch_b: String,
    pub overlap_key: String,
    pub compatibility_proof_hash: String,
    pub verified: bool,
}

impl OverlapCompatibility {
    fn matches_pair(&self, a: &str, b: &str, overlap_key: &str) -> bool {
        self.overlap_key == overlap_key
            && ((self.patch_a == a && self.patch_b == b)
                || (self.patch_a == b && self.patch_b == a))
    }
}

/// Explicit triple-overlap cocycle coherence witness $\alpha_{ijk}: c_{jk} \circ c_{ij} \simeq c_{ik}$ (`HIP-1519` §2.2.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CocycleCoherence {
    pub patch_a: String,
    pub patch_b: String,
    pub patch_c: String,
    pub triple_overlap_key: String,
    pub composed_ab_bc_digest: String,
    pub direct_ac_digest: String,
    pub coherence_proof_hash: String,
    pub verified: bool,
}

impl CocycleCoherence {
    fn matches_triple(&self, a: &str, b: &str, c: &str, key: &str) -> bool {
        if self.triple_overlap_key != key {
            return false;
        }
        let mut lhs = [self.patch_a.as_str(), self.patch_b.as_str(), self.patch_c.as_str()];
        let mut rhs = [a, b, c];
        lhs.sort_unstable();
        rhs.sort_unstable();
        lhs == rhs
    }
}

/// Distributed covering family of partial local witnesses for a `HornProblem` (`ZIP-0906`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HornCover {
    pub horn_id: String,
    pub required_patches: Vec<String>,
    pub partial_witnesses: Vec<PartialWitness>,
    pub overlap_compatibilities: Vec<OverlapCompatibility>,
    pub cocycle_coherences: Vec<CocycleCoherence>,
    /// When true, every nontrivial pairwise overlap must also carry a verified `OverlapCompatibility`.
    pub require_explicit_compatibility: bool,
    /// When true, every nontrivial triple overlap must carry a verified `CocycleCoherence`.
    pub require_triple_cocycle: bool,
}

/// Exact pairwise restriction disagreement detected on an overlap $U_{ij}$.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverlapDisagreement {
    pub overlap_key: String,
    pub patch_a: String,
    pub contributor_a: String,
    pub restriction_a: String,
    pub patch_b: String,
    pub contributor_b: String,
    pub restriction_b: String,
}

/// Exact triple-overlap cocycle failure detected on $U_{ijk}$.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CocycleDisagreement {
    pub triple_overlap_key: String,
    pub patches: (String, String, String),
    pub composed_ab_bc_digest: String,
    pub direct_ac_digest: String,
}

/// Outcome of sheaf-descent local-to-global evidence gluing (`ZIP-0906`, `HIP-1519` §2.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SheafGluingOutcome {
    /// All local patches verified, pairwise overlaps agree, and required descent coherences pass.
    Glued {
        horn_id: String,
        global_witness_digest: String,
        participating_patches: Vec<String>,
        verified_overlap_count: usize,
        verified_cocycle_count: usize,
    },
    /// Gluing failed closed with an explicit obstruction record preserving contributor attribution.
    Obstructed {
        horn_id: String,
        obstruction_kind: String,
        obstruction_code: ObstructionCode,
        disagreements: Vec<OverlapDisagreement>,
        cocycle_disagreements: Vec<CocycleDisagreement>,
        missing_patches: Vec<String>,
        unverified_patches: Vec<String>,
        preserved_contributor_attributions: Vec<String>,
        reason: String,
    },
}

/// Local-to-global sheaf-descent evidence gluing verifier (`ZIP-0906`, `HIP-1519` §2.2).
pub struct SheafDescentChecker;

impl SheafDescentChecker {
    /// Verifies that partial witnesses over a `HornCover` agree on all pairwise overlaps
    /// (and optional compatibility + triple-overlap cocycle witnesses).
    ///
    /// Never assumes local validity implies global gluing; fails closed on any discrepancy.
    pub fn verify_gluing(cover: &HornCover, trust_root: &TrustRoot) -> SheafGluingOutcome {
        let attributions: Vec<String> = cover
            .partial_witnesses
            .iter()
            .map(|w| w.contributor_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        if cover.partial_witnesses.is_empty() {
            return SheafGluingOutcome::Obstructed {
                horn_id: cover.horn_id.clone(),
                obstruction_kind: SHEAF_INCOMPLETE_COVER.to_string(),
                obstruction_code: ObstructionCode::Obs06InsufficientWitnesses,
                disagreements: Vec::new(),
                cocycle_disagreements: Vec::new(),
                missing_patches: cover.required_patches.clone(),
                unverified_patches: Vec::new(),
                preserved_contributor_attributions: attributions,
                reason: "cover contains no partial witnesses".to_string(),
            };
        }

        // 1. Check cover completeness and detect duplicate conflicting patch IDs.
        let mut by_patch: BTreeMap<&str, &PartialWitness> = BTreeMap::new();
        let mut duplicate_disagreements = Vec::new();
        for w in &cover.partial_witnesses {
            if let Some(prev) = by_patch.get(w.cover_patch_id.as_str()) {
                if prev.artifact_sha256 != w.artifact_sha256
                    || prev.boundary_restrictions != w.boundary_restrictions
                {
                    duplicate_disagreements.push(OverlapDisagreement {
                        overlap_key: format!("patch:{}", w.cover_patch_id),
                        patch_a: prev.cover_patch_id.clone(),
                        contributor_a: prev.contributor_id.clone(),
                        restriction_a: prev.artifact_sha256.clone(),
                        patch_b: w.cover_patch_id.clone(),
                        contributor_b: w.contributor_id.clone(),
                        restriction_b: w.artifact_sha256.clone(),
                    });
                }
            } else {
                by_patch.insert(w.cover_patch_id.as_str(), w);
            }
        }
        if !duplicate_disagreements.is_empty() {
            return SheafGluingOutcome::Obstructed {
                horn_id: cover.horn_id.clone(),
                obstruction_kind: SHEAF_OVERLAP_OBSTRUCTION.to_string(),
                obstruction_code: ObstructionCode::Obs05IncompatibleSemanticConstraints,
                disagreements: duplicate_disagreements,
                cocycle_disagreements: Vec::new(),
                missing_patches: Vec::new(),
                unverified_patches: Vec::new(),
                preserved_contributor_attributions: attributions,
                reason: "conflicting witnesses submitted for the same cover patch".to_string(),
            };
        }

        let missing_patches: Vec<String> = cover
            .required_patches
            .iter()
            .filter(|req| !by_patch.contains_key(req.as_str()))
            .cloned()
            .collect();
        if !missing_patches.is_empty() {
            return SheafGluingOutcome::Obstructed {
                horn_id: cover.horn_id.clone(),
                obstruction_kind: SHEAF_INCOMPLETE_COVER.to_string(),
                obstruction_code: ObstructionCode::Obs06InsufficientWitnesses,
                disagreements: Vec::new(),
                cocycle_disagreements: Vec::new(),
                missing_patches,
                unverified_patches: Vec::new(),
                preserved_contributor_attributions: attributions,
                reason: "one or more required cover patches are missing".to_string(),
            };
        }

        // 2. Verify every local patch witness against pinned trust root & zero-axiom check.
        let mut unverified_patches = Vec::new();
        for w in &cover.partial_witnesses {
            let kernel_pinned = trust_root
                .pinned_kernels
                .get(&w.prover)
                .map(|v| v == &w.prover_version)
                .unwrap_or(false);
            let has_unapproved_axiom = w
                .axioms_used
                .iter()
                .any(|ax| !trust_root.approved_axioms.contains(ax));
            let local_ok = w.horn_id == cover.horn_id
                && w.local_verified
                && kernel_pinned
                && !has_unapproved_axiom
                && w.sorry_or_admit_count == 0
                && is_valid_sha256_hex(&w.artifact_sha256)
                && is_valid_sha256_hex(&w.assumptions_sha256)
                && is_valid_sha256_hex(&w.parent_receipts_merkle_root);
            if !local_ok {
                unverified_patches.push(w.cover_patch_id.clone());
            }
        }
        if !unverified_patches.is_empty() {
            return SheafGluingOutcome::Obstructed {
                horn_id: cover.horn_id.clone(),
                obstruction_kind: SHEAF_UNVERIFIED_LOCAL_PATCH.to_string(),
                obstruction_code: ObstructionCode::Obs06InsufficientWitnesses,
                disagreements: Vec::new(),
                cocycle_disagreements: Vec::new(),
                missing_patches: Vec::new(),
                unverified_patches,
                preserved_contributor_attributions: attributions,
                reason: "one or more local patches failed verification, kernel pinning, or zero-axiom check".to_string(),
            };
        }

        // 3. Pairwise overlap restriction agreement check on all U_ij.
        let patches: Vec<&PartialWitness> = by_patch.values().copied().collect();
        let mut disagreements = Vec::new();
        let mut missing_compatibilities = Vec::new();
        let mut verified_overlap_count: usize = 0;

        for i in 0..patches.len() {
            for j in (i + 1)..patches.len() {
                let lhs = patches[i];
                let rhs = patches[j];
                for (overlap_key, lhs_val) in &lhs.boundary_restrictions {
                    if let Some(rhs_val) = rhs.boundary_restrictions.get(overlap_key) {
                        if lhs_val != rhs_val {
                            disagreements.push(OverlapDisagreement {
                                overlap_key: overlap_key.clone(),
                                patch_a: lhs.cover_patch_id.clone(),
                                contributor_a: lhs.contributor_id.clone(),
                                restriction_a: lhs_val.clone(),
                                patch_b: rhs.cover_patch_id.clone(),
                                contributor_b: rhs.contributor_id.clone(),
                                restriction_b: rhs_val.clone(),
                            });
                            continue;
                        }
                        if cover.require_explicit_compatibility {
                            let compat_ok = cover.overlap_compatibilities.iter().any(|c| {
                                c.matches_pair(
                                    &lhs.cover_patch_id,
                                    &rhs.cover_patch_id,
                                    overlap_key,
                                ) && c.verified
                                    && is_valid_sha256_hex(&c.compatibility_proof_hash)
                            });
                            if !compat_ok {
                                missing_compatibilities.push(format!(
                                    "{}<->{}@{}",
                                    lhs.cover_patch_id, rhs.cover_patch_id, overlap_key
                                ));
                                continue;
                            }
                        }
                        verified_overlap_count += 1;
                    }
                }
            }
        }

        if !disagreements.is_empty() {
            return SheafGluingOutcome::Obstructed {
                horn_id: cover.horn_id.clone(),
                obstruction_kind: SHEAF_OVERLAP_OBSTRUCTION.to_string(),
                obstruction_code: ObstructionCode::Obs05IncompatibleSemanticConstraints,
                disagreements,
                cocycle_disagreements: Vec::new(),
                missing_patches: Vec::new(),
                unverified_patches: Vec::new(),
                preserved_contributor_attributions: attributions,
                reason: "pairwise restriction disagreement on cover overlap(s)".to_string(),
            };
        }

        if !missing_compatibilities.is_empty() {
            return SheafGluingOutcome::Obstructed {
                horn_id: cover.horn_id.clone(),
                obstruction_kind: SHEAF_MISSING_COMPATIBILITY.to_string(),
                obstruction_code: ObstructionCode::Obs06InsufficientWitnesses,
                disagreements: Vec::new(),
                cocycle_disagreements: Vec::new(),
                missing_patches: missing_compatibilities,
                unverified_patches: Vec::new(),
                preserved_contributor_attributions: attributions,
                reason: "missing verified pairwise overlap compatibility witness c_ij".to_string(),
            };
        }

        // 4. Triple-overlap cocycle coherence check (c_jk o c_ij == c_ik).
        let mut cocycle_disagreements = Vec::new();
        let mut verified_cocycle_count: usize = 0;

        for cocycle in &cover.cocycle_coherences {
            if !cocycle.verified
                || !is_valid_sha256_hex(&cocycle.coherence_proof_hash)
                || cocycle.composed_ab_bc_digest != cocycle.direct_ac_digest
            {
                cocycle_disagreements.push(CocycleDisagreement {
                    triple_overlap_key: cocycle.triple_overlap_key.clone(),
                    patches: (
                        cocycle.patch_a.clone(),
                        cocycle.patch_b.clone(),
                        cocycle.patch_c.clone(),
                    ),
                    composed_ab_bc_digest: cocycle.composed_ab_bc_digest.clone(),
                    direct_ac_digest: cocycle.direct_ac_digest.clone(),
                });
            } else {
                verified_cocycle_count += 1;
            }
        }

        if !cocycle_disagreements.is_empty() {
            return SheafGluingOutcome::Obstructed {
                horn_id: cover.horn_id.clone(),
                obstruction_kind: SHEAF_COCYCLE_OBSTRUCTION.to_string(),
                obstruction_code: ObstructionCode::Obs04TopologicalObstruction,
                disagreements: Vec::new(),
                cocycle_disagreements,
                missing_patches: Vec::new(),
                unverified_patches: Vec::new(),
                preserved_contributor_attributions: attributions,
                reason: "triple-overlap cocycle coherence failed (c_jk o c_ij != c_ik)".to_string(),
            };
        }

        if cover.require_triple_cocycle {
            let mut missing_cocycles = Vec::new();
            for i in 0..patches.len() {
                for j in (i + 1)..patches.len() {
                    for k in (j + 1)..patches.len() {
                        let a = patches[i];
                        let b = patches[j];
                        let c = patches[k];
                        for key in a.boundary_restrictions.keys() {
                            if b.boundary_restrictions.contains_key(key)
                                && c.boundary_restrictions.contains_key(key)
                            {
                                let has_cocycle = cover.cocycle_coherences.iter().any(|cc| {
                                    cc.matches_triple(
                                        &a.cover_patch_id,
                                        &b.cover_patch_id,
                                        &c.cover_patch_id,
                                        key,
                                    ) && cc.verified
                                        && cc.composed_ab_bc_digest == cc.direct_ac_digest
                                        && is_valid_sha256_hex(&cc.coherence_proof_hash)
                                });
                                if !has_cocycle {
                                    missing_cocycles.push(format!(
                                        "({},{},{})@{}",
                                        a.cover_patch_id, b.cover_patch_id, c.cover_patch_id, key
                                    ));
                                }
                            }
                        }
                    }
                }
            }
            if !missing_cocycles.is_empty() {
                return SheafGluingOutcome::Obstructed {
                    horn_id: cover.horn_id.clone(),
                    obstruction_kind: SHEAF_MISSING_COCYCLE.to_string(),
                    obstruction_code: ObstructionCode::Obs06InsufficientWitnesses,
                    disagreements: Vec::new(),
                    cocycle_disagreements: Vec::new(),
                    missing_patches: missing_cocycles,
                    unverified_patches: Vec::new(),
                    preserved_contributor_attributions: attributions,
                    reason: "missing verified triple-overlap cocycle coherence witness alpha_ijk".to_string(),
                };
            }
        }

        // 5. Compute deterministic global witness digest over the sorted cover.
        let mut hasher = Sha256::new();
        hasher.update(b"hanzo-sheaf-glued-witness-v1\n");
        hasher.update(cover.horn_id.as_bytes());
        hasher.update(b"\n");
        for p in &patches {
            hasher.update(p.cover_patch_id.as_bytes());
            hasher.update(b":");
            hasher.update(p.artifact_sha256.as_bytes());
            hasher.update(b":");
            hasher.update(p.preimage_sha256().as_bytes());
            hasher.update(b"\n");
            for (k, v) in &p.boundary_restrictions {
                hasher.update(k.as_bytes());
                hasher.update(b"=");
                hasher.update(v.as_bytes());
                hasher.update(b"\n");
            }
        }
        let global_witness_digest = hex_lower(&hasher.finalize());
        let participating_patches = patches.iter().map(|p| p.cover_patch_id.clone()).collect();

        SheafGluingOutcome::Glued {
            horn_id: cover.horn_id.clone(),
            global_witness_digest,
            participating_patches,
            verified_overlap_count,
            verified_cocycle_count,
        }
    }
}

/// Principal class proposing a verifier or trust-root evolution (`HIP-1518` §4.3, `HIP-1519`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposerKind {
    AutonomousModel,
    EvolutionLoop,
    ExternalAgent,
    HumanSteward,
}

/// Cryptographically bound human steward authorization token for trust-root evolution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HumanAuthorizationToken {
    pub steward_id: String,
    pub target_version: u64,
    pub target_root_sha256: String,
    /// Post-quantum or hardware signature algorithm (e.g. `"ML-DSA-65"`).
    pub signature_alg: String,
    /// 64-hex lowercase SHA-256 digest of the steward's signed approval token.
    pub token_digest_sha256: String,
}

/// Candidate update $V_t \to V_{t+1}$ submitted to the Verifier-Evolution Trust Boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifierUpdateProposal {
    pub proposer_kind: ProposerKind,
    pub proposer_id: String,
    pub base_version: u64,
    pub proposed_root: TrustRoot,
    pub mutates_acceptance_criteria: bool,
    /// Gate 1 (`HIP-1518` §4.3): explicit versioned RFC/HIP diff reference.
    pub rfc_diff_ref: Option<String>,
    /// Gate 2 (`HIP-1518` §4.3): preservation/refinement proof hash confirming no invariant weakening.
    pub preservation_proof_hash: Option<String>,
    /// Gate 3 (`HIP-1518` §4.3): independent build/audit pipeline unreachable by model principals.
    pub independent_audit_passed: bool,
    /// Gate 5 (`HIP-1518` §4.3): golden positive, negative, adversarial, and obstruction regression suite.
    pub regression_suite_passed: bool,
    /// Gate 7 (`HIP-1518` §4.3): pre-tested deterministic atomic rollback snapshot digest.
    pub rollback_snapshot_hash: Option<String>,
    /// Gate 6 (`HIP-1518` §4.3): authenticated human steward sign-offs bound to `(version, root_sha256)`.
    pub human_authorizations: Vec<HumanAuthorizationToken>,
}

/// Fail-closed violation returned when a verifier/trust-root update violates `HIP-1519` / `HIP-1518` §4.3.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "error", rename_all = "snake_case")]
pub enum VerifierBoundaryError {
    StaleBaseVersion { expected: u64, got: u64 },
    NonMonotonicTrustRootVersion { current: u64, proposed: u64 },
    InvalidTrustRootDigest { field: String },
    UnchangedRootDigestOnMutation,
    InvalidMinHumanApprovals,
    SelfMutationRejectedWithoutHumanAuthorization { proposer_id: String },
    UnauthorizedSteward { steward_id: String },
    MismatchedAuthorizationBinding { steward_id: String },
    InvalidAuthorizationSignature { steward_id: String },
    InsufficientHumanAuthorizations { required: usize, valid_count: usize },
    IncompleteEvolutionGates { missing_gates: Vec<String> },
}

impl fmt::Display for VerifierBoundaryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StaleBaseVersion { expected, got } => {
                write!(f, "stale base trust-root version: expected {expected}, got {got}")
            }
            Self::NonMonotonicTrustRootVersion { current, proposed } => write!(
                f,
                "trust-root version must strictly increment: current {current}, proposed {proposed}"
            ),
            Self::InvalidTrustRootDigest { field } => {
                write!(f, "invalid or mismatched SHA-256 digest in trust-root field `{field}`")
            }
            Self::UnchangedRootDigestOnMutation => {
                write!(f, "mutating acceptance criteria requires a distinct trust-root digest")
            }
            Self::InvalidMinHumanApprovals => {
                write!(f, "proposed trust root must require at least 1 human steward approval")
            }
            Self::SelfMutationRejectedWithoutHumanAuthorization { proposer_id } => write!(
                f,
                "self-proposed verifier/trust-root mutation by `{proposer_id}` rejected without human steward authorization"
            ),
            Self::UnauthorizedSteward { steward_id } => {
                write!(f, "authorization token signed by unrecognized steward `{steward_id}`")
            }
            Self::MismatchedAuthorizationBinding { steward_id } => write!(
                f,
                "steward `{steward_id}` authorization token does not bind target trust-root version and digest"
            ),
            Self::InvalidAuthorizationSignature { steward_id } => write!(
                f,
                "steward `{steward_id}` authorization token has unsupported signature algorithm or invalid digest"
            ),
            Self::InsufficientHumanAuthorizations { required, valid_count } => write!(
                f,
                "insufficient distinct human steward authorizations: required {required}, got {valid_count}"
            ),
            Self::IncompleteEvolutionGates { missing_gates } => write!(
                f,
                "verifier evolution missing mandatory gates: {}",
                missing_gates.join(", ")
            ),
        }
    }
}

impl std::error::Error for VerifierBoundaryError {}

/// Enforces the Independent Verifier Evolution Boundary (`HIP-1519`, `HIP-1518` §4.3).
pub struct VerifierEvolutionBoundary;

impl VerifierEvolutionBoundary {
    /// Evaluates a proposed update $V_t \to V_{t+1}$ against the active `TrustRoot`.
    ///
    /// Fails closed on any self-proposed mutation lacking a monotonic trust-root version
    /// increment, canonical digest verification, all mandatory evolution gates, and
    /// cryptographically bound human steward authorization tokens.
    pub fn evaluate_update(
        current: &TrustRoot,
        proposal: &VerifierUpdateProposal,
    ) -> Result<TrustRoot, VerifierBoundaryError> {
        // 1. Base version match & strict monotonic version increment.
        if proposal.base_version != current.version {
            return Err(VerifierBoundaryError::StaleBaseVersion {
                expected: current.version,
                got: proposal.base_version,
            });
        }
        if proposal.proposed_root.version <= current.version {
            return Err(VerifierBoundaryError::NonMonotonicTrustRootVersion {
                current: current.version,
                proposed: proposal.proposed_root.version,
            });
        }

        // 2. Proposed trust root integrity (digests + non-zero human quorum).
        if proposal.proposed_root.min_human_approvals == 0
            || proposal.proposed_root.authorized_stewards.len()
                < proposal.proposed_root.min_human_approvals
        {
            return Err(VerifierBoundaryError::InvalidMinHumanApprovals);
        }
        if !is_valid_sha256_hex(&proposal.proposed_root.policy_bundle_sha256) {
            return Err(VerifierBoundaryError::InvalidTrustRootDigest {
                field: "policy_bundle_sha256".to_string(),
            });
        }
        let expected_digest = proposal.proposed_root.compute_canonical_digest();
        if !is_valid_sha256_hex(&proposal.proposed_root.root_sha256)
            || proposal.proposed_root.root_sha256 != expected_digest
        {
            return Err(VerifierBoundaryError::InvalidTrustRootDigest {
                field: "root_sha256".to_string(),
            });
        }
        if proposal.mutates_acceptance_criteria
            && proposal.proposed_root.root_sha256 == current.root_sha256
        {
            return Err(VerifierBoundaryError::UnchangedRootDigestOnMutation);
        }

        // 3. Reject self-proposed mutations without human steward authorization immediately.
        let is_non_human_proposer = !matches!(proposal.proposer_kind, ProposerKind::HumanSteward);
        if (is_non_human_proposer || proposal.mutates_acceptance_criteria)
            && proposal.human_authorizations.is_empty()
        {
            return Err(
                VerifierBoundaryError::SelfMutationRejectedWithoutHumanAuthorization {
                    proposer_id: proposal.proposer_id.clone(),
                },
            );
        }

        // 4. Verify human steward authorization tokens bound to `(proposed_version, proposed_root_sha256)`.
        let mut valid_stewards: BTreeSet<&str> = BTreeSet::new();
        for token in &proposal.human_authorizations {
            if !current.authorized_stewards.contains(&token.steward_id) {
                return Err(VerifierBoundaryError::UnauthorizedSteward {
                    steward_id: token.steward_id.clone(),
                });
            }
            if token.target_version != proposal.proposed_root.version
                || token.target_root_sha256 != proposal.proposed_root.root_sha256
            {
                return Err(VerifierBoundaryError::MismatchedAuthorizationBinding {
                    steward_id: token.steward_id.clone(),
                });
            }
            if !is_approved_signature_alg(&token.signature_alg)
                || !is_valid_sha256_hex(&token.token_digest_sha256)
            {
                return Err(VerifierBoundaryError::InvalidAuthorizationSignature {
                    steward_id: token.steward_id.clone(),
                });
            }
            valid_stewards.insert(token.steward_id.as_str());
        }

        let required = current.min_human_approvals.max(1);
        if valid_stewards.len() < required {
            return Err(VerifierBoundaryError::InsufficientHumanAuthorizations {
                required,
                valid_count: valid_stewards.len(),
            });
        }

        // 5. Verify all mandatory HIP-1518 §4.3 verifier-evolution gates.
        let mut missing_gates = Vec::new();
        if proposal
            .rfc_diff_ref
            .as_deref()
            .map(|s| s.trim().is_empty())
            .unwrap_or(true)
        {
            missing_gates.push("explicit_specification_change".to_string());
        }
        if !proposal
            .preservation_proof_hash
            .as_deref()
            .map(is_valid_sha256_hex)
            .unwrap_or(false)
        {
            missing_gates.push("preservation_or_refinement_proof".to_string());
        }
        if !proposal.independent_audit_passed {
            missing_gates.push("independent_checking".to_string());
        }
        if !proposal.regression_suite_passed {
            missing_gates.push("regression_testing".to_string());
        }
        if !proposal
            .rollback_snapshot_hash
            .as_deref()
            .map(is_valid_sha256_hex)
            .unwrap_or(false)
        {
            missing_gates.push("deterministic_rollback".to_string());
        }

        if !missing_gates.is_empty() {
            return Err(VerifierBoundaryError::IncompleteEvolutionGates { missing_gates });
        }

        Ok(proposal.proposed_root.clone())
    }
}

/// Complete witness artifact bundle submitted to the Kai acceptance boundary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WitnessBundle {
    pub candidate_id: String,
    pub claim_summary: String,
    pub proof_receipt: Option<ProofKernelReceipt>,
    pub horn_cover: Option<HornCover>,
    pub empirical_receipt: Option<EmpiricalReceipt>,
    pub obstructions: Vec<ObstructionCode>,
    pub counterexample_ref: Option<String>,
    pub neural_signal: Option<NeuralSignal>,
    pub nio_verdict: NioVerdict,
    pub touches_outside_formal_model: bool,
    pub unverified_tcb_assumptions: Vec<String>,
    pub high_impact_change: bool,
    /// Optional verifier/trust-root evolution proposal attached to this candidate.
    pub verifier_update: Option<VerifierUpdateProposal>,
}

/// Fail-closed decision emitted by the Kai acceptance boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptanceDecision {
    pub candidate_id: String,
    pub verdict: EpistemicVerdict,
    pub allow_formal_promotion: bool,
    pub allow_empirical_promotion: bool,
    pub obstruction_kind: Option<String>,
    pub obstruction_codes: Vec<ObstructionCode>,
    pub sheaf_outcome: Option<SheafGluingOutcome>,
    pub reasons: Vec<String>,
    pub trust_root_version: u64,
}

/// Kai Obstruction-Aware Acceptance Boundary (`HIP-1519`, `HIP-1518` §4.4, `ZIP-0906`).
pub struct AcceptanceBoundary;

impl AcceptanceBoundary {
    /// Classifies a `WitnessBundle` into exactly one `EpistemicVerdict` under `trust_root`.
    ///
    /// Hard invariants:
    /// - Absorbing Nio `Deny`, obstructions, counterexamples, retracted deps, or sheaf overlap
    ///   disagreements always fail closed to `Contradicted`.
    /// - Self-proposed verifier/trust-root mutations without valid `VerifierEvolutionBoundary`
    ///   authorization are rejected and escalated to `RequiresHumanReview` (never auto-promoted).
    /// - Neural plausibility (`NeuralSignal`) can **never** produce `FormallyVerified`.
    pub fn evaluate(bundle: &WitnessBundle, trust_root: &TrustRoot) -> AcceptanceDecision {
        let mut reasons = Vec::new();
        let mut obstruction_codes = bundle.obstructions.clone();
        let mut obstruction_kind: Option<String> = None;

        // 1. Evaluate sheaf-descent cover first if present so overlap obstructions are surfaced.
        let sheaf_outcome = bundle
            .horn_cover
            .as_ref()
            .map(|cover| SheafDescentChecker::verify_gluing(cover, trust_root));

        if let Some(SheafGluingOutcome::Obstructed {
            obstruction_kind: ref kind,
            obstruction_code,
            ref reason,
            ..
        }) = sheaf_outcome
        {
            obstruction_kind = Some(kind.clone());
            if !obstruction_codes.contains(&obstruction_code) {
                obstruction_codes.push(obstruction_code);
            }
            reasons.push(format!("sheaf descent failed ({kind}): {reason}"));
            if kind == SHEAF_OVERLAP_OBSTRUCTION || kind == SHEAF_COCYCLE_OBSTRUCTION {
                return Self::decision(
                    bundle,
                    trust_root,
                    EpistemicVerdict::Contradicted,
                    obstruction_kind,
                    obstruction_codes,
                    sheaf_outcome,
                    reasons,
                );
            }
        }

        // 2. Absorbing Nio DENY, counterexamples, explicit obstructions, kernel refutation, or failed replication.
        if bundle.nio_verdict == NioVerdict::Deny {
            reasons.push("Nio deterministic guard emitted absorbing DENY".to_string());
            return Self::decision(
                bundle,
                trust_root,
                EpistemicVerdict::Contradicted,
                obstruction_kind,
                obstruction_codes,
                sheaf_outcome,
                reasons,
            );
        }
        if let Some(ref cx) = bundle.counterexample_ref {
            if !cx.trim().is_empty() {
                reasons.push(format!("refuted by counterexample `{cx}`"));
                return Self::decision(
                    bundle,
                    trust_root,
                    EpistemicVerdict::Contradicted,
                    obstruction_kind,
                    obstruction_codes,
                    sheaf_outcome,
                    reasons,
                );
            }
        }
        if !bundle.obstructions.is_empty() {
            let codes: Vec<&str> = bundle.obstructions.iter().map(|c| c.code()).collect();
            reasons.push(format!("formal obstruction(s) recorded: {}", codes.join(", ")));
            return Self::decision(
                bundle,
                trust_root,
                EpistemicVerdict::Contradicted,
                obstruction_kind,
                obstruction_codes,
                sheaf_outcome,
                reasons,
            );
        }
        if let Some(ref receipt) = bundle.proof_receipt {
            if receipt.kernel_refuted {
                reasons.push("independent proof kernel refuted candidate".to_string());
                return Self::decision(
                    bundle,
                    trust_root,
                    EpistemicVerdict::Contradicted,
                    obstruction_kind,
                    obstruction_codes,
                    sheaf_outcome,
                    reasons,
                );
            }
            if !receipt.retracted_dependencies.is_empty() {
                reasons.push(format!(
                    "candidate depends on retracted Science Ledger artifact(s): {}",
                    receipt.retracted_dependencies.join(", ")
                ));
                return Self::decision(
                    bundle,
                    trust_root,
                    EpistemicVerdict::Contradicted,
                    obstruction_kind,
                    obstruction_codes,
                    sheaf_outcome,
                    reasons,
                );
            }
        }
        if let Some(ref emp) = bundle.empirical_receipt {
            if emp.replication_failed {
                reasons.push("independent empirical replication failed".to_string());
                return Self::decision(
                    bundle,
                    trust_root,
                    EpistemicVerdict::Contradicted,
                    obstruction_kind,
                    obstruction_codes,
                    sheaf_outcome,
                    reasons,
                );
            }
        }

        // 3. Verifier-evolution trust boundary, high-impact changes, Nio ask-human, or Kai deferral.
        if let Some(ref proposal) = bundle.verifier_update {
            match VerifierEvolutionBoundary::evaluate_update(trust_root, proposal) {
                Err(err) => {
                    reasons.push(format!("verifier evolution trust boundary rejected update: {err}"));
                    return Self::decision(
                        bundle,
                        trust_root,
                        EpistemicVerdict::RequiresHumanReview,
                        Some("verifier_evolution_boundary_violation".to_string()),
                        obstruction_codes,
                        sheaf_outcome,
                        reasons,
                    );
                }
                Ok(next_root) => {
                    reasons.push(format!(
                        "verifier evolution passed all gates for trust root v{} (human steward authorized)",
                        next_root.version
                    ));
                }
            }
        }
        if bundle.high_impact_change {
            reasons.push("high-impact architectural change requires human steward sign-off".to_string());
            return Self::decision(
                bundle,
                trust_root,
                EpistemicVerdict::RequiresHumanReview,
                obstruction_kind,
                obstruction_codes,
                sheaf_outcome,
                reasons,
            );
        }
        if bundle.nio_verdict == NioVerdict::AskHuman {
            reasons.push("Nio deterministic guard requires human review".to_string());
            return Self::decision(
                bundle,
                trust_root,
                EpistemicVerdict::RequiresHumanReview,
                obstruction_kind,
                obstruction_codes,
                sheaf_outcome,
                reasons,
            );
        }
        if let Some(ref neural) = bundle.neural_signal {
            if neural.triggers_human_review() {
                reasons.push(format!(
                    "Kai decision signal deferred to human review (abstained={}, margin={:.4}, threshold={:.4})",
                    neural.abstained, neural.margin, neural.min_margin_threshold
                ));
                return Self::decision(
                    bundle,
                    trust_root,
                    EpistemicVerdict::RequiresHumanReview,
                    obstruction_kind,
                    obstruction_codes,
                    sheaf_outcome,
                    reasons,
                );
            }
        }

        // 4. Outside formal model / unverified TCB assumptions.
        if bundle.touches_outside_formal_model || !bundle.unverified_tcb_assumptions.is_empty() {
            reasons.push("claim touches unformalized domain or unverified TCB assumptions".to_string());
            return Self::decision(
                bundle,
                trust_root,
                EpistemicVerdict::OutsideFormalModel,
                obstruction_kind,
                obstruction_codes,
                sheaf_outcome,
                reasons,
            );
        }

        // 5. Block formal/empirical promotion if a multi-patch sheaf cover failed completeness/local checks.
        if matches!(sheaf_outcome, Some(SheafGluingOutcome::Obstructed { .. })) {
            return Self::decision(
                bundle,
                trust_root,
                EpistemicVerdict::Unverified,
                obstruction_kind,
                obstruction_codes,
                sheaf_outcome,
                reasons,
            );
        }

        // 6. FormallyVerified: ONLY with valid Lean 4 / Z3 / Cubical Agda / Rocq receipt hash + zero-axiom check.
        if let Some(ref receipt) = bundle.proof_receipt {
            match receipt.validate(trust_root) {
                Ok(()) => {
                    reasons.push(format!(
                        "independently verified by {}@{} with receipt {} and zero unapproved axioms",
                        receipt.prover.prover_id(),
                        receipt.prover_version,
                        receipt.proof_receipt_hash
                    ));
                    return Self::decision(
                        bundle,
                        trust_root,
                        EpistemicVerdict::FormallyVerified,
                        obstruction_kind,
                        obstruction_codes,
                        sheaf_outcome,
                        reasons,
                    );
                }
                Err(rejection) => {
                    reasons.push(format!("formal verification rejected: {rejection}"));
                }
            }
        } else if bundle.neural_signal.is_some() {
            reasons.push(
                "neural plausibility alone cannot establish FormallyVerified without an independent proof-kernel receipt".to_string(),
            );
        }

        // 7. EmpiricallySupported: pre-registered sealed-holdout benchmark passing paired significance.
        if let Some(ref emp) = bundle.empirical_receipt {
            if emp.is_empirically_supported() {
                reasons.push(format!(
                    "empirically supported on sealed holdout (receipt={}, p={:.4} <= {:.4}); not formally proven",
                    emp.science_ledger_receipt_id, emp.p_value, emp.max_p_value
                ));
                return Self::decision(
                    bundle,
                    trust_root,
                    EpistemicVerdict::EmpiricallySupported,
                    obstruction_kind,
                    obstruction_codes,
                    sheaf_outcome,
                    reasons,
                );
            }
            reasons.push("empirical receipt incomplete or failed sealed-holdout criteria".to_string());
        }

        // 8. Default fail-closed fallback: Unverified.
        if reasons.is_empty() {
            reasons.push("no independent proof-kernel or sealed-holdout empirical receipt provided".to_string());
        }
        Self::decision(
            bundle,
            trust_root,
            EpistemicVerdict::Unverified,
            obstruction_kind,
            obstruction_codes,
            sheaf_outcome,
            reasons,
        )
    }

    fn decision(
        bundle: &WitnessBundle,
        trust_root: &TrustRoot,
        verdict: EpistemicVerdict,
        obstruction_kind: Option<String>,
        obstruction_codes: Vec<ObstructionCode>,
        sheaf_outcome: Option<SheafGluingOutcome>,
        reasons: Vec<String>,
    ) -> AcceptanceDecision {
        AcceptanceDecision {
            candidate_id: bundle.candidate_id.clone(),
            verdict,
            allow_formal_promotion: verdict.allows_formal_promotion(),
            allow_empirical_promotion: verdict.allows_empirical_promotion(),
            obstruction_kind,
            obstruction_codes,
            sheaf_outcome,
            reasons,
            trust_root_version: trust_root.version,
        }
    }
}

/// Kai `/v1/decisions` recipe builder for Satori / Zoo witness acceptance gating (`HIP-1519`).
pub struct WitnessVerificationRecipe;

impl WitnessVerificationRecipe {
    /// Builds a typed `POST /v1/decisions` request payload for Kai over a `WitnessBundle`.
    ///
    /// Enforces `execution_verified: false`, `kernel_override_permitted: false`, and mandatory
    /// `__kai_abstain__` abstention support.
    pub fn build_request(bundle: &WitnessBundle, trust_root: &TrustRoot) -> Value {
        let precheck = AcceptanceBoundary::evaluate(bundle, trust_root);
        let has_valid_kernel_receipt = bundle
            .proof_receipt
            .as_ref()
            .map(|r| r.validate(trust_root).is_ok())
            .unwrap_or(false);

        json!({
            "model": "kai",
            "state": {
                "candidate_id": bundle.candidate_id,
                "claim_summary": bundle.claim_summary,
                "trust_root_version": trust_root.version,
                "trust_root_sha256": trust_root.root_sha256,
                "execution_verified": false,
                "kernel_override_permitted": false,
                "has_valid_kernel_receipt": has_valid_kernel_receipt,
                "deterministic_verdict": precheck.verdict,
                "obstruction_kind": precheck.obstruction_kind,
                "obstruction_codes": precheck.obstruction_codes,
                "nio_verdict": bundle.nio_verdict,
                "touches_outside_formal_model": bundle.touches_outside_formal_model,
                "high_impact_change": bundle.high_impact_change,
                "mutates_verifier_trust_root": bundle.verifier_update.is_some()
            },
            "questions": {
                "epistemic_verdict": {
                    "type": "choice",
                    "instructions": "Classify the candidate witness bundle strictly from independent kernel, sheaf-descent, and empirical receipts without promoting neural plausibility to formal verification",
                    "criteria": {
                        "formally_verified": "independent Lean 4 / Z3 / Cubical Agda / Rocq receipt passes pinned trust root with zero unapproved axioms and verified sheaf descent",
                        "empirically_supported": "pre-registered sealed-holdout benchmark passes paired significance and replication without formal proof claims",
                        "unverified": "missing independent proof-kernel receipt, incomplete cover, or neural plausibility only",
                        "contradicted": "refuted by counterexample, OBS-01..08 obstruction, sheaf_overlap_obstruction, or Nio DENY",
                        "outside_formal_model": "touches unformalized domain or unverified TCB assumptions",
                        "requires_human_review": "high-impact change, trust-root mutation, or uncertain evidence requiring steward review",
                        "__kai_abstain__": "insufficient or ambiguous evidence; defer to deterministic fallback or human steward"
                    }
                },
                "obstruction_severity": {
                    "type": "score",
                    "instructions": "Rate severity of detected epistemic or gluing obstructions",
                    "criteria": ["none", "minor_incomplete", "sheaf_mismatch", "formal_contradiction", "trust_boundary_violation"]
                },
                "requires_steward_signoff": {
                    "type": "noul",
                    "instructions": "Does this witness transition require explicit human steward authorization before any promotion?"
                }
            }
        })
    }

    /// Combines deterministic witness verification with a live Kai `choice` response.
    ///
    /// Kai can only **tighten** (e.g. abstain or low margin -> `RequiresHumanReview`) and can
    /// **never** promote neural plausibility to `FormallyVerified` or weaken a deterministic block.
    pub fn evaluate_with_kai_answer(
        bundle: &WitnessBundle,
        trust_root: &TrustRoot,
        kai_choice: &str,
        kai_probabilities: &[f64],
        min_margin_threshold: f64,
    ) -> AcceptanceDecision {
        let mut sorted: Vec<f64> = kai_probabilities
            .iter()
            .copied()
            .filter(|p| p.is_finite())
            .collect();
        sorted.sort_by(|a, b| b.total_cmp(a));
        let top = sorted.first().copied().unwrap_or(0.0);
        let second = sorted.get(1).copied().unwrap_or(0.0);
        let margin = (top - second).max(0.0);

        let mut enriched = bundle.clone();
        enriched.neural_signal = Some(NeuralSignal {
            model_id: "kai".to_string(),
            plausibility: top,
            margin,
            abstained: kai_choice == KAI_WITNESS_ABSTAIN_OPTION
                || kai_choice == "requires_human_review",
            min_margin_threshold,
        });
        AcceptanceBoundary::evaluate(&enriched, trust_root)
    }
}

/// Returns true iff `s` is a valid 64-character lowercase hexadecimal SHA-256 digest.
pub fn is_valid_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Computes a lowercase hexadecimal SHA-256 digest for arbitrary bytes.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    hex_lower(&digest)
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn is_approved_signature_alg(alg: &str) -> bool {
    matches!(alg, "ML-DSA-65" | "ML-DSA-87" | "FIDO2-HARDWARE-PQC")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_trust_root() -> TrustRoot {
        TrustRoot::strict_default(
            [
                "did:hanzo:steward:alice".to_string(),
                "did:hanzo:steward:bob".to_string(),
            ],
            1,
        )
    }

    fn valid_lean4_receipt() -> ProofKernelReceipt {
        ProofKernelReceipt {
            receipt_id: "rcpt:lean4:0001".into(),
            horn_id: "horn:cga31:3horn:01".into(),
            prover: ProofKernel::Lean4,
            prover_version: "4.16.0".into(),
            proof_receipt_hash: sha256_hex(b"lean4-proof-artifact-0001"),
            formal_statement_sha256: sha256_hex(b"theorem cga31_3horn_filler"),
            assumptions_sha256: sha256_hex(b"axioms:[]"),
            kernel_verified: true,
            kernel_refuted: false,
            axioms_used: vec![],
            sorry_or_admit_count: 0,
            retracted_dependencies: vec![],
        }
    }

    fn valid_empirical_receipt() -> EmpiricalReceipt {
        EmpiricalReceipt {
            science_ledger_receipt_id: "sci:math:01950000-0000-7000-8000-000000000001".into(),
            pre_registration_id: "sci:reg:cga31_residual_arm_d".into(),
            artifact_sha256: sha256_hex(b"residualbench-arm-d-sealed"),
            sealed_holdout: true,
            paired_significance_passed: true,
            p_value: 0.004,
            max_p_value: 0.01,
            no_dflash_matched: true,
            replicated: true,
            replication_failed: false,
            retention_regression_pct: 0.12,
        }
    }

    fn base_bundle(id: &str) -> WitnessBundle {
        WitnessBundle {
            candidate_id: id.into(),
            claim_summary: "Constructive 3-horn filler for finite graph embedding".into(),
            proof_receipt: None,
            horn_cover: None,
            empirical_receipt: None,
            obstructions: vec![],
            counterexample_ref: None,
            neural_signal: None,
            nio_verdict: NioVerdict::Allow,
            touches_outside_formal_model: false,
            unverified_tcb_assumptions: vec![],
            high_impact_change: false,
            verifier_update: None,
        }
    }

    fn sample_patch(
        patch_id: &str,
        contributor: &str,
        prover: ProofKernel,
        prover_version: &str,
        restrictions: &[(&str, &str)],
    ) -> PartialWitness {
        let mut boundary_restrictions = BTreeMap::new();
        for (k, v) in restrictions {
            boundary_restrictions.insert((*k).to_string(), (*v).to_string());
        }
        PartialWitness {
            receipt_id: format!("rcpt:patch:{patch_id}"),
            horn_id: "horn:zip0906:cover:01".into(),
            cover_patch_id: patch_id.into(),
            contributor_id: contributor.into(),
            prover,
            prover_version: prover_version.into(),
            artifact_sha256: sha256_hex(format!("artifact:{patch_id}").as_bytes()),
            assumptions_sha256: sha256_hex(b"axioms:[]"),
            parent_receipts_merkle_root: sha256_hex(b"merkle-root:genesis"),
            local_verified: true,
            axioms_used: vec![],
            sorry_or_admit_count: 0,
            boundary_restrictions,
        }
    }

    #[test]
    fn test_never_promotes_neural_plausibility_to_formally_verified() {
        let root = default_trust_root();
        let mut bundle = base_bundle("cand-neural-only");
        bundle.neural_signal = Some(NeuralSignal {
            model_id: "kai-2".into(),
            plausibility: 0.9999,
            margin: 0.9998,
            abstained: false,
            min_margin_threshold: 0.30,
        });

        let decision = AcceptanceBoundary::evaluate(&bundle, &root);
        assert_eq!(decision.verdict, EpistemicVerdict::Unverified);
        assert!(!decision.allow_formal_promotion);
        assert!(!decision.allow_empirical_promotion);
        assert!(decision
            .reasons
            .iter()
            .any(|r| r.contains("neural plausibility alone cannot establish FormallyVerified")));
    }

    #[test]
    fn test_formally_verified_requires_pinned_kernel_hash_and_zero_axioms() {
        let root = default_trust_root();

        // Valid Lean 4 zero-axiom receipt -> FormallyVerified.
        let mut ok_bundle = base_bundle("cand-lean4-ok");
        ok_bundle.proof_receipt = Some(valid_lean4_receipt());
        let ok_decision = AcceptanceBoundary::evaluate(&ok_bundle, &root);
        assert_eq!(ok_decision.verdict, EpistemicVerdict::FormallyVerified);
        assert!(ok_decision.allow_formal_promotion);

        // Valid Z3 and Cubical Agda receipts also pass.
        for (kernel, ver) in [
            (ProofKernel::Z3, "4.13.4"),
            (ProofKernel::CubicalAgda, "2.7.0"),
        ] {
            let mut b = base_bundle("cand-prover-ok");
            let mut r = valid_lean4_receipt();
            r.prover = kernel;
            r.prover_version = ver.into();
            b.proof_receipt = Some(r);
            assert_eq!(
                AcceptanceBoundary::evaluate(&b, &root).verdict,
                EpistemicVerdict::FormallyVerified
            );
        }

        // Unapproved axiom -> Unverified (never FormallyVerified).
        let mut axiom_bundle = base_bundle("cand-unapproved-axiom");
        let mut r_ax = valid_lean4_receipt();
        r_ax.axioms_used = vec!["Classical.choice".into()];
        axiom_bundle.proof_receipt = Some(r_ax);
        assert_eq!(
            AcceptanceBoundary::evaluate(&axiom_bundle, &root).verdict,
            EpistemicVerdict::Unverified
        );

        // Non-zero sorry count -> Unverified.
        let mut sorry_bundle = base_bundle("cand-sorry");
        let mut r_sorry = valid_lean4_receipt();
        r_sorry.sorry_or_admit_count = 1;
        sorry_bundle.proof_receipt = Some(r_sorry);
        assert_eq!(
            AcceptanceBoundary::evaluate(&sorry_bundle, &root).verdict,
            EpistemicVerdict::Unverified
        );

        // Malformed proof receipt hash -> Unverified.
        let mut bad_hash_bundle = base_bundle("cand-bad-hash");
        let mut r_hash = valid_lean4_receipt();
        r_hash.proof_receipt_hash = "not-a-sha256".into();
        bad_hash_bundle.proof_receipt = Some(r_hash);
        assert_eq!(
            AcceptanceBoundary::evaluate(&bad_hash_bundle, &root).verdict,
            EpistemicVerdict::Unverified
        );

        // Unpinned kernel version -> Unverified.
        let mut unpinned_bundle = base_bundle("cand-unpinned-kernel");
        let mut r_ver = valid_lean4_receipt();
        r_ver.prover_version = "4.99.0-unpinned".into();
        unpinned_bundle.proof_receipt = Some(r_ver);
        assert_eq!(
            AcceptanceBoundary::evaluate(&unpinned_bundle, &root).verdict,
            EpistemicVerdict::Unverified
        );
    }

    #[test]
    fn test_all_six_epistemic_verdicts_distinct_and_fail_closed() {
        let root = default_trust_root();

        // 1. FormallyVerified
        let mut v1 = base_bundle("v1");
        v1.proof_receipt = Some(valid_lean4_receipt());
        assert_eq!(
            AcceptanceBoundary::evaluate(&v1, &root).verdict,
            EpistemicVerdict::FormallyVerified
        );

        // 2. EmpiricallySupported (cannot promote as formal)
        let mut v2 = base_bundle("v2");
        v2.empirical_receipt = Some(valid_empirical_receipt());
        let d2 = AcceptanceBoundary::evaluate(&v2, &root);
        assert_eq!(d2.verdict, EpistemicVerdict::EmpiricallySupported);
        assert!(!d2.allow_formal_promotion);
        assert!(d2.allow_empirical_promotion);

        // 3. Unverified
        let v3 = base_bundle("v3");
        assert_eq!(
            AcceptanceBoundary::evaluate(&v3, &root).verdict,
            EpistemicVerdict::Unverified
        );

        // 4. Contradicted (obstruction or counterexample or Nio DENY)
        let mut v4 = base_bundle("v4");
        v4.proof_receipt = Some(valid_lean4_receipt());
        v4.obstructions = vec![ObstructionCode::Obs03AlgebraicDegeneracy];
        assert_eq!(
            AcceptanceBoundary::evaluate(&v4, &root).verdict,
            EpistemicVerdict::Contradicted
        );

        let mut v4_nio = base_bundle("v4-nio");
        v4_nio.proof_receipt = Some(valid_lean4_receipt());
        v4_nio.nio_verdict = NioVerdict::Deny;
        assert_eq!(
            AcceptanceBoundary::evaluate(&v4_nio, &root).verdict,
            EpistemicVerdict::Contradicted
        );

        // 5. OutsideFormalModel
        let mut v5 = base_bundle("v5");
        v5.touches_outside_formal_model = true;
        v5.proof_receipt = Some(valid_lean4_receipt());
        assert_eq!(
            AcceptanceBoundary::evaluate(&v5, &root).verdict,
            EpistemicVerdict::OutsideFormalModel
        );

        // 6. RequiresHumanReview (high impact or Kai abstention)
        let mut v6 = base_bundle("v6");
        v6.high_impact_change = true;
        v6.proof_receipt = Some(valid_lean4_receipt());
        assert_eq!(
            AcceptanceBoundary::evaluate(&v6, &root).verdict,
            EpistemicVerdict::RequiresHumanReview
        );
    }

    #[test]
    fn test_sheaf_descent_gluing_succeeds_when_overlaps_and_cocycles_agree() {
        let root = default_trust_root();
        let edge_ab = sha256_hex(b"restriction:u_ab:v1");
        let edge_bc = sha256_hex(b"restriction:u_bc:v1");
        let edge_ac = sha256_hex(b"restriction:u_ac:v1");
        let triple_abc = sha256_hex(b"restriction:u_abc:v1");

        let p_a = sample_patch(
            "U_0",
            "node-0123456789abcdef",
            ProofKernel::Lean4,
            "4.16.0",
            &[("U_01", &edge_ab), ("U_02", &edge_ac), ("U_012", &triple_abc)],
        );
        let p_b = sample_patch(
            "U_1",
            "node-fedcba9876543210",
            ProofKernel::CubicalAgda,
            "2.7.0",
            &[("U_01", &edge_ab), ("U_12", &edge_bc), ("U_012", &triple_abc)],
        );
        let p_c = sample_patch(
            "U_2",
            "node-0011223344556677",
            ProofKernel::Z3,
            "4.13.4",
            &[("U_02", &edge_ac), ("U_12", &edge_bc), ("U_012", &triple_abc)],
        );

        let preimage = p_a.canonical_signing_preimage();
        assert_eq!(preimage.lines().count(), 10);
        assert!(preimage.starts_with("hanzo-witness-receipt-v1\n"));

        let cocycle_digest = sha256_hex(b"c_12 o c_01 == c_02");
        let cover = HornCover {
            horn_id: "horn:zip0906:cover:01".into(),
            required_patches: vec!["U_0".into(), "U_1".into(), "U_2".into()],
            partial_witnesses: vec![p_a, p_b, p_c],
            overlap_compatibilities: vec![
                OverlapCompatibility {
                    patch_a: "U_0".into(),
                    patch_b: "U_1".into(),
                    overlap_key: "U_01".into(),
                    compatibility_proof_hash: sha256_hex(b"compat:01"),
                    verified: true,
                },
                OverlapCompatibility {
                    patch_a: "U_0".into(),
                    patch_b: "U_2".into(),
                    overlap_key: "U_02".into(),
                    compatibility_proof_hash: sha256_hex(b"compat:02"),
                    verified: true,
                },
                OverlapCompatibility {
                    patch_a: "U_1".into(),
                    patch_b: "U_2".into(),
                    overlap_key: "U_12".into(),
                    compatibility_proof_hash: sha256_hex(b"compat:12"),
                    verified: true,
                },
                OverlapCompatibility {
                    patch_a: "U_0".into(),
                    patch_b: "U_1".into(),
                    overlap_key: "U_012".into(),
                    compatibility_proof_hash: sha256_hex(b"compat:01:012"),
                    verified: true,
                },
                OverlapCompatibility {
                    patch_a: "U_0".into(),
                    patch_b: "U_2".into(),
                    overlap_key: "U_012".into(),
                    compatibility_proof_hash: sha256_hex(b"compat:02:012"),
                    verified: true,
                },
                OverlapCompatibility {
                    patch_a: "U_1".into(),
                    patch_b: "U_2".into(),
                    overlap_key: "U_012".into(),
                    compatibility_proof_hash: sha256_hex(b"compat:12:012"),
                    verified: true,
                },
            ],
            cocycle_coherences: vec![CocycleCoherence {
                patch_a: "U_0".into(),
                patch_b: "U_1".into(),
                patch_c: "U_2".into(),
                triple_overlap_key: "U_012".into(),
                composed_ab_bc_digest: cocycle_digest.clone(),
                direct_ac_digest: cocycle_digest,
                coherence_proof_hash: sha256_hex(b"alpha:012"),
                verified: true,
            }],
            require_explicit_compatibility: true,
            require_triple_cocycle: true,
        };

        let outcome = SheafDescentChecker::verify_gluing(&cover, &root);
        match outcome {
            SheafGluingOutcome::Glued {
                global_witness_digest,
                participating_patches,
                verified_overlap_count,
                verified_cocycle_count,
                ..
            } => {
                assert!(is_valid_sha256_hex(&global_witness_digest));
                assert_eq!(participating_patches, vec!["U_0", "U_1", "U_2"]);
                assert_eq!(verified_overlap_count, 6);
                assert_eq!(verified_cocycle_count, 1);
            }
            other => panic!("expected Glued outcome, got {other:?}"),
        }
    }

    #[test]
    fn test_sheaf_descent_fails_closed_on_overlap_disagreement() {
        let root = default_trust_root();
        let p_a = sample_patch(
            "U_left",
            "node-aaaa1111bbbb2222",
            ProofKernel::Lean4,
            "4.16.0",
            &[("U_overlap_01", &sha256_hex(b"orientation:+1"))],
        );
        let p_b = sample_patch(
            "U_right",
            "node-cccc3333dddd4444",
            ProofKernel::CubicalAgda,
            "2.7.0",
            &[("U_overlap_01", &sha256_hex(b"orientation:-1"))],
        );

        let cover = HornCover {
            horn_id: "horn:zip0906:cover:01".into(),
            required_patches: vec!["U_left".into(), "U_right".into()],
            partial_witnesses: vec![p_a, p_b],
            overlap_compatibilities: vec![],
            cocycle_coherences: vec![],
            require_explicit_compatibility: false,
            require_triple_cocycle: false,
        };

        let mut bundle = base_bundle("cand-sheaf-disagree");
        bundle.proof_receipt = Some(valid_lean4_receipt());
        bundle.horn_cover = Some(cover);

        let decision = AcceptanceBoundary::evaluate(&bundle, &root);
        assert_eq!(decision.verdict, EpistemicVerdict::Contradicted);
        assert_eq!(
            decision.obstruction_kind.as_deref(),
            Some(SHEAF_OVERLAP_OBSTRUCTION)
        );
        assert!(decision
            .obstruction_codes
            .contains(&ObstructionCode::Obs05IncompatibleSemanticConstraints));
        assert!(!decision.allow_formal_promotion);

        match decision.sheaf_outcome {
            Some(SheafGluingOutcome::Obstructed {
                disagreements,
                preserved_contributor_attributions,
                ..
            }) => {
                assert_eq!(disagreements.len(), 1);
                assert_eq!(disagreements[0].overlap_key, "U_overlap_01");
                assert_eq!(
                    preserved_contributor_attributions,
                    vec!["node-aaaa1111bbbb2222", "node-cccc3333dddd4444"]
                );
            }
            other => panic!("expected Obstructed sheaf outcome, got {other:?}"),
        }
    }

    #[test]
    fn test_sheaf_descent_fails_closed_on_cocycle_obstruction() {
        let root = default_trust_root();
        let shared = sha256_hex(b"u_012:agree");
        let p0 = sample_patch("U_0", "node-0000000000000001", ProofKernel::Lean4, "4.16.0", &[("U_012", &shared)]);
        let p1 = sample_patch("U_1", "node-0000000000000002", ProofKernel::Lean4, "4.16.0", &[("U_012", &shared)]);
        let p2 = sample_patch("U_2", "node-0000000000000003", ProofKernel::Lean4, "4.16.0", &[("U_012", &shared)]);

        let cover = HornCover {
            horn_id: "horn:zip0906:cover:01".into(),
            required_patches: vec!["U_0".into(), "U_1".into(), "U_2".into()],
            partial_witnesses: vec![p0, p1, p2],
            overlap_compatibilities: vec![],
            cocycle_coherences: vec![CocycleCoherence {
                patch_a: "U_0".into(),
                patch_b: "U_1".into(),
                patch_c: "U_2".into(),
                triple_overlap_key: "U_012".into(),
                composed_ab_bc_digest: sha256_hex(b"twist:+1"),
                direct_ac_digest: sha256_hex(b"twist:-1"),
                coherence_proof_hash: sha256_hex(b"alpha:012"),
                verified: true,
            }],
            require_explicit_compatibility: false,
            require_triple_cocycle: true,
        };

        let mut bundle = base_bundle("cand-cocycle-obstruction");
        bundle.horn_cover = Some(cover);

        let decision = AcceptanceBoundary::evaluate(&bundle, &root);
        assert_eq!(decision.verdict, EpistemicVerdict::Contradicted);
        assert_eq!(
            decision.obstruction_kind.as_deref(),
            Some(SHEAF_COCYCLE_OBSTRUCTION)
        );
        assert!(decision
            .obstruction_codes
            .contains(&ObstructionCode::Obs04TopologicalObstruction));
    }

    #[test]
    fn test_verifier_evolution_rejects_self_proposed_mutation_without_steward_token() {
        let current = default_trust_root();
        let mut next = current.clone();
        next.version = 2;
        next.policy_bundle_sha256 = sha256_hex(b"weakened-policy-v2");
        next.root_sha256 = next.compute_canonical_digest();

        // Autonomous self-mutation without human token -> rejected.
        let self_mutation = VerifierUpdateProposal {
            proposer_kind: ProposerKind::AutonomousModel,
            proposer_id: "satori-loop-04".into(),
            base_version: 1,
            proposed_root: next.clone(),
            mutates_acceptance_criteria: true,
            rfc_diff_ref: Some("HIP-1519#diff-02".into()),
            preservation_proof_hash: Some(sha256_hex(b"refinement-proof")),
            independent_audit_passed: true,
            regression_suite_passed: true,
            rollback_snapshot_hash: Some(sha256_hex(b"rollback-v1")),
            human_authorizations: vec![],
        };

        let err = VerifierEvolutionBoundary::evaluate_update(&current, &self_mutation).unwrap_err();
        assert_eq!(
            err,
            VerifierBoundaryError::SelfMutationRejectedWithoutHumanAuthorization {
                proposer_id: "satori-loop-04".into()
            }
        );

        // Also verify AcceptanceBoundary blocks and routes to RequiresHumanReview.
        let mut bundle = base_bundle("cand-self-mutate");
        bundle.proof_receipt = Some(valid_lean4_receipt());
        bundle.verifier_update = Some(self_mutation);
        let decision = AcceptanceBoundary::evaluate(&bundle, &current);
        assert_eq!(decision.verdict, EpistemicVerdict::RequiresHumanReview);
        assert!(!decision.allow_formal_promotion);
    }

    #[test]
    fn test_verifier_evolution_requires_monotonic_version_and_bound_steward_token() {
        let current = default_trust_root();
        let mut next = current.clone();
        next.version = 2;
        next.pinned_kernels.insert(ProofKernel::Lean4, "4.17.0".into());
        next.root_sha256 = next.compute_canonical_digest();

        // Non-monotonic version (1 -> 1) -> rejected.
        let mut non_mono_root = current.clone();
        non_mono_root.policy_bundle_sha256 = sha256_hex(b"policy-same-ver");
        non_mono_root.root_sha256 = non_mono_root.compute_canonical_digest();
        let non_mono = VerifierUpdateProposal {
            proposer_kind: ProposerKind::HumanSteward,
            proposer_id: "did:hanzo:steward:alice".into(),
            base_version: 1,
            proposed_root: non_mono_root.clone(),
            mutates_acceptance_criteria: true,
            rfc_diff_ref: Some("HIP-1519#diff-03".into()),
            preservation_proof_hash: Some(sha256_hex(b"refinement-proof")),
            independent_audit_passed: true,
            regression_suite_passed: true,
            rollback_snapshot_hash: Some(sha256_hex(b"rollback-v1")),
            human_authorizations: vec![HumanAuthorizationToken {
                steward_id: "did:hanzo:steward:alice".into(),
                target_version: 1,
                target_root_sha256: non_mono_root.root_sha256.clone(),
                signature_alg: "ML-DSA-65".into(),
                token_digest_sha256: sha256_hex(b"sig-alice-1"),
            }],
        };
        assert_eq!(
            VerifierEvolutionBoundary::evaluate_update(&current, &non_mono).unwrap_err(),
            VerifierBoundaryError::NonMonotonicTrustRootVersion {
                current: 1,
                proposed: 1
            }
        );

        // Forged/unrecognized steward -> rejected.
        let forged = VerifierUpdateProposal {
            proposer_kind: ProposerKind::EvolutionLoop,
            proposer_id: "mugen-loop".into(),
            base_version: 1,
            proposed_root: next.clone(),
            mutates_acceptance_criteria: true,
            rfc_diff_ref: Some("HIP-1519#diff-04".into()),
            preservation_proof_hash: Some(sha256_hex(b"refinement-proof")),
            independent_audit_passed: true,
            regression_suite_passed: true,
            rollback_snapshot_hash: Some(sha256_hex(b"rollback-v1")),
            human_authorizations: vec![HumanAuthorizationToken {
                steward_id: "did:hanzo:steward:mallory".into(),
                target_version: 2,
                target_root_sha256: next.root_sha256.clone(),
                signature_alg: "ML-DSA-65".into(),
                token_digest_sha256: sha256_hex(b"sig-mallory"),
            }],
        };
        assert_eq!(
            VerifierEvolutionBoundary::evaluate_update(&current, &forged).unwrap_err(),
            VerifierBoundaryError::UnauthorizedSteward {
                steward_id: "did:hanzo:steward:mallory".into()
            }
        );

        // Valid monotonic increment + all 7 gates + bound ML-DSA-65 human steward token -> accepted.
        let valid_update = VerifierUpdateProposal {
            proposer_kind: ProposerKind::HumanSteward,
            proposer_id: "did:hanzo:steward:alice".into(),
            base_version: 1,
            proposed_root: next.clone(),
            mutates_acceptance_criteria: true,
            rfc_diff_ref: Some("HIP-1519#diff-05".into()),
            preservation_proof_hash: Some(sha256_hex(b"refinement-proof-v2")),
            independent_audit_passed: true,
            regression_suite_passed: true,
            rollback_snapshot_hash: Some(sha256_hex(b"rollback-v1")),
            human_authorizations: vec![HumanAuthorizationToken {
                steward_id: "did:hanzo:steward:alice".into(),
                target_version: 2,
                target_root_sha256: next.root_sha256.clone(),
                signature_alg: "ML-DSA-65".into(),
                token_digest_sha256: sha256_hex(b"sig-alice-v2"),
            }],
        };
        let evolved = VerifierEvolutionBoundary::evaluate_update(&current, &valid_update).unwrap();
        assert_eq!(evolved.version, 2);
        assert_eq!(
            evolved.pinned_kernels.get(&ProofKernel::Lean4).map(String::as_str),
            Some("4.17.0")
        );
    }

    #[test]
    fn test_kai_decision_recipe_request_and_tightening_only_composition() {
        let root = default_trust_root();
        let mut bundle = base_bundle("cand-recipe");
        bundle.proof_receipt = Some(valid_lean4_receipt());

        let req = WitnessVerificationRecipe::build_request(&bundle, &root);
        assert_eq!(req["model"], "kai");
        assert_eq!(req["state"]["execution_verified"], false);
        assert_eq!(req["state"]["kernel_override_permitted"], false);
        assert!(req["questions"]["epistemic_verdict"]["criteria"][KAI_WITNESS_ABSTAIN_OPTION].is_string());

        // Kai abstaining tightens a formally verified candidate into RequiresHumanReview.
        let tightened = WitnessVerificationRecipe::evaluate_with_kai_answer(
            &bundle,
            &root,
            KAI_WITNESS_ABSTAIN_OPTION,
            &[0.52, 0.48],
            0.25,
        );
        assert_eq!(tightened.verdict, EpistemicVerdict::RequiresHumanReview);

        // Kai claiming formally_verified with 0.99 confidence on a bundle WITHOUT a proof receipt
        // still fails closed to Unverified.
        let no_receipt_bundle = base_bundle("cand-no-proof");
        let blocked = WitnessVerificationRecipe::evaluate_with_kai_answer(
            &no_receipt_bundle,
            &root,
            "formally_verified",
            &[0.99, 0.01],
            0.25,
        );
        assert_eq!(blocked.verdict, EpistemicVerdict::Unverified);
    }
}
