//! Hanzo Kai Recipes: Modular, production-grade decision patterns.
//!
//! Reusable recipes across retail, industrial systems, commerce, and intelligent routing.

pub mod gen;
pub mod industrial;
pub mod kata;
pub mod retail;
pub mod routing;
pub mod witness;
pub mod zen;

pub use gen::{GenSession, GenTurn, GenWorkflowRecipe};
pub use industrial::{EquipmentReadinessRecipe, PowertrainTradeRecipe};
pub use kata::{CodingTriageState, KataAgentLoopRecipe, TriageAction};
pub use retail::{PricingGuardrailRecipe, ReturnsFraudRecipe, ShelfInventoryRecipe};
pub use routing::{ConfidenceGate, ModelSuitabilityRecipe};
pub use witness::{
    AcceptanceBoundary, AcceptanceDecision, CocycleCoherence, CocycleDisagreement,
    ContributionKind, EmpiricalReceipt, EpistemicVerdict, FormalReceiptRejection, HornCover,
    HumanAuthorizationToken, NeuralSignal, NioVerdict, ObstructionCode, OverlapCompatibility,
    OverlapDisagreement, PartialWitness, ProofKernel, ProofKernelReceipt, ProposerKind,
    SheafDescentChecker, SheafGluingOutcome, TrustRoot, VerifierBoundaryError,
    VerifierEvolutionBoundary, VerifierUpdateProposal, WitnessBundle, WitnessVerificationRecipe,
    KAI_WITNESS_ABSTAIN_OPTION, SHEAF_COCYCLE_OBSTRUCTION, SHEAF_INCOMPLETE_COVER,
    SHEAF_MISSING_COCYCLE, SHEAF_MISSING_COMPATIBILITY, SHEAF_OVERLAP_OBSTRUCTION,
    SHEAF_UNVERIFIED_LOCAL_PATCH,
};
pub use zen::{ChatMessage, ZenChatConfig, ZenChatRecipe, ZenStreamAccumulator};
