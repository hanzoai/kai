//! Integration tests verifying `recipes/21_witness_acceptance_boundary` JSON contracts
//! and multi-component Kai witness acceptance, ZIP-0906 sheaf descent, and HIP-1519
//! verifier-evolution trust-boundary invariants.

use kai_recipes::witness::{
    derive_mldsa65_verifying_key_hex, sha256_hex, AcceptanceBoundary, EmpiricalReceipt,
    EpistemicVerdict, HornCover, HumanAuthorizationToken, NeuralSignal, NioVerdict,
    ObstructionCode, PartialWitness, ProofKernel, ProofKernelReceipt, ProposerKind,
    SheafDescentChecker, SheafGluingOutcome, TenGateCertificate, TrustRoot,
    VerifierBoundaryError, VerifierEvolutionBoundary, VerifierUpdateProposal, WitnessBundle,
    WitnessVerificationRecipe, KAI_WITNESS_ABSTAIN_OPTION, SHEAF_INCOMPLETE_COVER,
    SHEAF_OVERLAP_OBSTRUCTION, SHEAF_UNVERIFIED_LOCAL_PATCH,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;

const ALICE_SEED: [u8; 32] = [0x31; 32];
const BOB_SEED: [u8; 32] = [0x32; 32];
const PROVER_CI_SEED: [u8; 32] = [0x33; 32];
const PROVER_CI_KEY_ID: &str = "prover-ci:integration";

fn recipe_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("21_witness_acceptance_boundary")
}

#[test]
fn test_recipe_21_request_and_expect_json_contract() {
    let dir = recipe_dir();
    let req_raw = std::fs::read_to_string(dir.join("request.json"))
        .expect("recipes/21_witness_acceptance_boundary/request.json must exist");
    let exp_raw = std::fs::read_to_string(dir.join("expect.json"))
        .expect("recipes/21_witness_acceptance_boundary/expect.json must exist");

    let req: Value = serde_json::from_str(&req_raw).expect("valid request.json");
    let exp: Value = serde_json::from_str(&exp_raw).expect("valid expect.json");

    assert_eq!(req["model"], "kai");
    assert_eq!(req["state"]["execution_verified"], false);
    assert_eq!(req["state"]["kernel_override_permitted"], false);
    assert_eq!(req["state"]["obstruction_kind"], SHEAF_OVERLAP_OBSTRUCTION);

    let criteria = req["questions"]["epistemic_verdict"]["criteria"]
        .as_object()
        .expect("epistemic_verdict criteria object");
    for required_key in [
        "formally_verified",
        "empirically_supported",
        "unverified",
        "contradicted",
        "outside_formal_model",
        "requires_human_review",
        KAI_WITNESS_ABSTAIN_OPTION,
    ] {
        assert!(
            criteria.contains_key(required_key),
            "missing verdict option `{required_key}` in recipe 21"
        );
    }

    let allowed = exp["epistemic_verdict"]
        .as_array()
        .expect("expect.json epistemic_verdict array");
    assert!(
        allowed.iter().any(|v| v == "contradicted"),
        "expect.json must expect contradicted on sheaf_overlap_obstruction"
    );
    assert!(
        !allowed.iter().any(|v| v == "formally_verified"),
        "expect.json must never accept formally_verified on obstructed input"
    );
}

#[test]
fn test_multi_patch_glued_cover_with_lean4_receipt_achieves_formally_verified() {
    let root = TrustRoot::strict_default(["did:hanzo:steward:alice".to_string()], 1)
        .with_steward_key(
            "did:hanzo:steward:alice",
            derive_mldsa65_verifying_key_hex(&ALICE_SEED),
        )
        .with_prover_ci_key(
            PROVER_CI_KEY_ID,
            derive_mldsa65_verifying_key_hex(&PROVER_CI_SEED),
        );
    let shared_edge = sha256_hex(b"shared-simplex-boundary:v1");

    let mut r0 = BTreeMap::new();
    r0.insert("face_01".into(), shared_edge.clone());
    let mut r1 = BTreeMap::new();
    r1.insert("face_01".into(), shared_edge);

    let cover = HornCover {
        horn_id: "horn:zoo:0906:glued".into(),
        required_patches: vec!["patch_0".into(), "patch_1".into()],
        partial_witnesses: vec![
            PartialWitness {
                receipt_id: "rcpt:p0".into(),
                horn_id: "horn:zoo:0906:glued".into(),
                cover_patch_id: "patch_0".into(),
                contributor_id: "node-0000111122223333".into(),
                prover: ProofKernel::Lean4,
                prover_version: "4.14.0".into(),
                artifact_sha256: sha256_hex(b"patch-0-lean4"),
                assumptions_sha256: sha256_hex(b"axioms:[]"),
                parent_receipts_merkle_root: sha256_hex(b"epoch-root"),
                local_verified: true,
                axioms_used: vec![],
                sorry_or_admit_count: 0,
                boundary_restrictions: r0,
            },
            PartialWitness {
                receipt_id: "rcpt:p1".into(),
                horn_id: "horn:zoo:0906:glued".into(),
                cover_patch_id: "patch_1".into(),
                contributor_id: "node-4444555566667777".into(),
                prover: ProofKernel::Z3,
                prover_version: "5.5.0".into(),
                artifact_sha256: sha256_hex(b"patch-1-z3"),
                assumptions_sha256: sha256_hex(b"axioms:[]"),
                parent_receipts_merkle_root: sha256_hex(b"epoch-root"),
                local_verified: true,
                axioms_used: vec![],
                sorry_or_admit_count: 0,
                boundary_restrictions: r1,
            },
        ],
        overlap_compatibilities: vec![],
        cocycle_coherences: vec![],
        require_explicit_compatibility: false,
        require_triple_cocycle: false,
    };

    let mut receipt = ProofKernelReceipt {
        receipt_id: "rcpt:global:01".into(),
        horn_id: "horn:zoo:0906:glued".into(),
        prover: ProofKernel::Lean4,
        prover_version: "4.14.0".into(),
        proof_receipt_hash: sha256_hex(b"global-glued-lean4-proof"),
        formal_statement_sha256: sha256_hex(b"stmt:global"),
        assumptions_sha256: sha256_hex(b"axioms:[]"),
        kernel_verified: true,
        kernel_refuted: false,
        axioms_used: vec![],
        sorry_or_admit_count: 0,
        retracted_dependencies: vec![],
        ten_gate_certificate: Some(TenGateCertificate::all_pass()),
        ci_attestation: None,
    };
    receipt
        .sign_ci_attestation_mldsa65(PROVER_CI_KEY_ID, &PROVER_CI_SEED)
        .expect("sign global receipt");

    let bundle = WitnessBundle {
        candidate_id: "cand-glued-formal".into(),
        claim_summary: "Two-patch distributed horn filler verified via Lean 4 + Z3".into(),
        proof_receipt: Some(receipt),
        horn_cover: Some(cover),
        empirical_receipt: None,
        obstructions: vec![],
        counterexample_ref: None,
        neural_signal: Some(NeuralSignal {
            model_id: "kai-2".into(),
            plausibility: 0.94,
            margin: 0.88,
            abstained: false,
            min_margin_threshold: 0.25,
        }),
        nio_verdict: NioVerdict::Allow,
        touches_outside_formal_model: false,
        unverified_tcb_assumptions: vec![],
        high_impact_change: false,
        verifier_update: None,
    };

    let decision = AcceptanceBoundary::evaluate(&bundle, &root);
    assert_eq!(decision.verdict, EpistemicVerdict::FormallyVerified);
    assert!(decision.allow_formal_promotion);
    assert!(matches!(
        decision.sheaf_outcome,
        Some(SheafGluingOutcome::Glued {
            verified_overlap_count: 1,
            ..
        })
    ));
}

#[test]
fn test_incomplete_cover_and_unverified_local_patch_block_promotion() {
    let root = TrustRoot::strict_default(["did:hanzo:steward:alice".to_string()], 1);

    let incomplete = HornCover {
        horn_id: "horn:incomplete".into(),
        required_patches: vec!["U_0".into(), "U_1".into()],
        partial_witnesses: vec![PartialWitness {
            receipt_id: "rcpt:u0".into(),
            horn_id: "horn:incomplete".into(),
            cover_patch_id: "U_0".into(),
            contributor_id: "node-aaaa0000bbbb1111".into(),
            prover: ProofKernel::Lean4,
            prover_version: "4.14.0".into(),
            artifact_sha256: sha256_hex(b"u0"),
            assumptions_sha256: sha256_hex(b"axioms:[]"),
            parent_receipts_merkle_root: sha256_hex(b"root"),
            local_verified: true,
            axioms_used: vec![],
            sorry_or_admit_count: 0,
            boundary_restrictions: BTreeMap::new(),
        }],
        overlap_compatibilities: vec![],
        cocycle_coherences: vec![],
        require_explicit_compatibility: false,
        require_triple_cocycle: false,
    };
    match SheafDescentChecker::verify_gluing(&incomplete, &root) {
        SheafGluingOutcome::Obstructed {
            obstruction_kind,
            obstruction_code,
            missing_patches,
            ..
        } => {
            assert_eq!(obstruction_kind, SHEAF_INCOMPLETE_COVER);
            assert_eq!(obstruction_code, ObstructionCode::Obs06InsufficientWitnesses);
            assert_eq!(missing_patches, vec!["U_1"]);
        }
        other => panic!("expected incomplete cover obstruction, got {other:?}"),
    }

    let mut unverified_local = incomplete.clone();
    unverified_local.required_patches = vec!["U_0".into()];
    unverified_local.partial_witnesses[0].axioms_used = vec!["UnapprovedAxiom".into()];
    match SheafDescentChecker::verify_gluing(&unverified_local, &root) {
        SheafGluingOutcome::Obstructed {
            obstruction_kind,
            unverified_patches,
            ..
        } => {
            assert_eq!(obstruction_kind, SHEAF_UNVERIFIED_LOCAL_PATCH);
            assert_eq!(unverified_patches, vec!["U_0"]);
        }
        other => panic!("expected unverified local patch obstruction, got {other:?}"),
    }
}

#[test]
fn test_empirical_support_cannot_upgrade_to_formal_and_retraction_contradicts() {
    let root = TrustRoot::strict_default(["did:hanzo:steward:alice".to_string()], 1);

    let bundle = WitnessBundle {
        candidate_id: "cand-emp-01".into(),
        claim_summary: "ResidualBench Arm D beats Arm A on sealed holdout".into(),
        proof_receipt: None,
        horn_cover: None,
        empirical_receipt: Some(EmpiricalReceipt {
            science_ledger_receipt_id: "sci:math:001".into(),
            pre_registration_id: "sci:reg:001".into(),
            artifact_sha256: sha256_hex(b"arm-d-bench"),
            sealed_holdout: true,
            paired_significance_passed: true,
            p_value: 0.002,
            max_p_value: 0.01,
            no_dflash_matched: true,
            replicated: true,
            replication_failed: false,
            retention_regression_pct: 0.05,
        }),
        obstructions: vec![],
        counterexample_ref: None,
        neural_signal: None,
        nio_verdict: NioVerdict::Allow,
        touches_outside_formal_model: false,
        unverified_tcb_assumptions: vec![],
        high_impact_change: false,
        verifier_update: None,
    };

    // Even if Kai outputs formally_verified at 0.99, verdict stays EmpiricallySupported.
    let decision = WitnessVerificationRecipe::evaluate_with_kai_answer(
        &bundle,
        &root,
        "formally_verified",
        &[0.99, 0.01],
        0.25,
    );
    assert_eq!(decision.verdict, EpistemicVerdict::EmpiricallySupported);
    assert!(!decision.allow_formal_promotion);
    assert!(decision.allow_empirical_promotion);

    // Retracted dependency on a proof receipt fails closed to Contradicted.
    let mut retracted = bundle;
    retracted.proof_receipt = Some(ProofKernelReceipt {
        receipt_id: "rcpt:ret".into(),
        horn_id: "horn:ret".into(),
        prover: ProofKernel::CubicalAgda,
        prover_version: "2.7.0".into(),
        proof_receipt_hash: sha256_hex(b"proof-ret"),
        formal_statement_sha256: sha256_hex(b"stmt-ret"),
        assumptions_sha256: sha256_hex(b"axioms:[]"),
        kernel_verified: true,
        kernel_refuted: false,
        axioms_used: vec![],
        sorry_or_admit_count: 0,
        retracted_dependencies: vec!["thm:upstream:retracted".into()],
        ten_gate_certificate: Some(TenGateCertificate::all_pass()),
        ci_attestation: None,
    });
    assert_eq!(
        AcceptanceBoundary::evaluate(&retracted, &root).verdict,
        EpistemicVerdict::Contradicted
    );
}

#[test]
fn test_two_of_two_human_steward_quorum_enforced_on_trust_root_evolution() {
    let root = TrustRoot::strict_default(
        [
            "did:hanzo:steward:alice".to_string(),
            "did:hanzo:steward:bob".to_string(),
        ],
        2,
    )
    .with_steward_key(
        "did:hanzo:steward:alice",
        derive_mldsa65_verifying_key_hex(&ALICE_SEED),
    )
    .with_steward_key(
        "did:hanzo:steward:bob",
        derive_mldsa65_verifying_key_hex(&BOB_SEED),
    );

    let mut next = root.clone();
    next.version = 2;
    next.policy_bundle_sha256 = sha256_hex(b"hanzo.kai.acceptance_policy.v2");
    next.root_sha256 = next.compute_canonical_digest();

    let alice_tok = HumanAuthorizationToken::sign_mldsa65(
        "did:hanzo:steward:alice",
        2,
        next.root_sha256.clone(),
        &ALICE_SEED,
    )
    .expect("alice sign");
    let bob_tok = HumanAuthorizationToken::sign_mldsa65(
        "did:hanzo:steward:bob",
        2,
        next.root_sha256.clone(),
        &BOB_SEED,
    )
    .expect("bob sign");

    // Duplicate token from the same steward must NOT satisfy 2-of-2 quorum.
    let dup_proposal = VerifierUpdateProposal {
        proposer_kind: ProposerKind::HumanSteward,
        proposer_id: "did:hanzo:steward:alice".into(),
        base_version: 1,
        proposed_root: next.clone(),
        mutates_acceptance_criteria: true,
        rfc_diff_ref: Some("HIP-1519#quorum-v2".into()),
        preservation_proof_hash: Some(sha256_hex(b"refinement-v2")),
        independent_audit_passed: true,
        regression_suite_passed: true,
        rollback_snapshot_hash: Some(sha256_hex(b"rollback-v1")),
        human_authorizations: vec![alice_tok.clone(), alice_tok.clone()],
    };
    assert_eq!(
        VerifierEvolutionBoundary::evaluate_update(&root, &dup_proposal).unwrap_err(),
        VerifierBoundaryError::InsufficientHumanAuthorizations {
            required: 2,
            valid_count: 1
        }
    );

    // Distinct cryptographically verified ML-DSA-65 tokens from alice + bob pass.
    let mut valid = dup_proposal;
    valid.human_authorizations = vec![alice_tok, bob_tok];
    let evolved = VerifierEvolutionBoundary::evaluate_update(&root, &valid)
        .expect("2-of-2 distinct stewards must succeed");
    assert_eq!(evolved.version, 2);
}
