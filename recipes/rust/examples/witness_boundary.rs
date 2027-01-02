//! End-to-end offline demonstration of the Kai Obstruction-Aware Decision Verifier,
//! ZIP-0906 Sheaf-Descent Evidence Gluing Checker, and HIP-1519 Verifier-Evolution Trust Boundary.

use kai_recipes::witness::{
    derive_mldsa65_verifying_key_hex, sha256_hex, AcceptanceBoundary, EpistemicVerdict, HornCover,
    HumanAuthorizationToken, NeuralSignal, NioVerdict, PartialWitness, ProofKernel,
    ProofKernelReceipt, ProposerKind, TenGateCertificate, TrustRoot, VerifierEvolutionBoundary,
    VerifierUpdateProposal, WitnessBundle, WitnessVerificationRecipe, SHEAF_OVERLAP_OBSTRUCTION,
};
use std::collections::BTreeMap;

fn main() {
    let alice_seed = [0x41u8; 32];
    let prover_ci_seed = [0x42u8; 32];
    let trust_root = TrustRoot::strict_default(["did:hanzo:steward:alice".to_string()], 1)
        .with_steward_key(
            "did:hanzo:steward:alice",
            derive_mldsa65_verifying_key_hex(&alice_seed),
        )
        .with_prover_ci_key(
            "prover-ci:demo",
            derive_mldsa65_verifying_key_hex(&prover_ci_seed),
        );

    // 1. Neural plausibility alone can never be promoted to FormallyVerified.
    let neural_only = WitnessBundle {
        candidate_id: "cand-neural-plausible".into(),
        claim_summary: "Unverified candidate backed only by high neural plausibility".into(),
        proof_receipt: None,
        horn_cover: None,
        empirical_receipt: None,
        obstructions: vec![],
        counterexample_ref: None,
        neural_signal: Some(NeuralSignal {
            model_id: "kai-2".into(),
            plausibility: 0.997,
            margin: 0.994,
            abstained: false,
            min_margin_threshold: 0.25,
        }),
        nio_verdict: NioVerdict::Allow,
        touches_outside_formal_model: false,
        unverified_tcb_assumptions: vec![],
        high_impact_change: false,
        verifier_update: None,
    };
    let d_neural = AcceptanceBoundary::evaluate(&neural_only, &trust_root);
    assert_eq!(d_neural.verdict, EpistemicVerdict::Unverified);
    println!(
        "[1] Neural-only candidate -> {:?} (formal_promotion={})",
        d_neural.verdict, d_neural.allow_formal_promotion
    );

    // 2. Zero-axiom Lean 4.14.0 proof receipt pinned to TrustRoot with 10-gate cert & ML-DSA-65 CI attestation -> FormallyVerified.
    let mut receipt = ProofKernelReceipt {
        receipt_id: "rcpt:lean4:2026-01".into(),
        horn_id: "horn:cga31:3horn:001".into(),
        prover: ProofKernel::Lean4,
        prover_version: "4.14.0".into(),
        proof_receipt_hash: sha256_hex(b"lean4-checked-3horn-filler-v1"),
        formal_statement_sha256: sha256_hex(b"stmt:cga31:3horn:001"),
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
        .sign_ci_attestation_mldsa65("prover-ci:demo", &prover_ci_seed)
        .expect("prover-CI signing");

    let lean4_bundle = WitnessBundle {
        candidate_id: "cand-lean4-verified".into(),
        claim_summary: "Machine-checked finite 3-horn filler with zero axioms".into(),
        proof_receipt: Some(receipt),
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
    };
    let d_formal = AcceptanceBoundary::evaluate(&lean4_bundle, &trust_root);
    assert_eq!(d_formal.verdict, EpistemicVerdict::FormallyVerified);
    println!(
        "[2] Lean 4 zero-axiom candidate -> {:?} (formal_promotion={})",
        d_formal.verdict, d_formal.allow_formal_promotion
    );

    // 3. ZIP-0906 Sheaf-descent overlap disagreement -> fails closed with sheaf_overlap_obstruction.
    let mut left_restrictions = BTreeMap::new();
    left_restrictions.insert("U_01".to_string(), sha256_hex(b"face-orientation:+1"));
    let mut right_restrictions = BTreeMap::new();
    right_restrictions.insert("U_01".to_string(), sha256_hex(b"face-orientation:-1"));

    let cover = HornCover {
        horn_id: "horn:zoo:0906:01".into(),
        required_patches: vec!["U_0".into(), "U_1".into()],
        partial_witnesses: vec![
            PartialWitness {
                receipt_id: "rcpt:u0".into(),
                horn_id: "horn:zoo:0906:01".into(),
                cover_patch_id: "U_0".into(),
                contributor_id: "node-1111222233334444".into(),
                prover: ProofKernel::Lean4,
                prover_version: "4.14.0".into(),
                artifact_sha256: sha256_hex(b"patch-u0"),
                assumptions_sha256: sha256_hex(b"axioms:[]"),
                parent_receipts_merkle_root: sha256_hex(b"root"),
                local_verified: true,
                axioms_used: vec![],
                sorry_or_admit_count: 0,
                boundary_restrictions: left_restrictions,
            },
            PartialWitness {
                receipt_id: "rcpt:u1".into(),
                horn_id: "horn:zoo:0906:01".into(),
                cover_patch_id: "U_1".into(),
                contributor_id: "node-5555666677778888".into(),
                prover: ProofKernel::CubicalAgda,
                prover_version: "2.7.0".into(),
                artifact_sha256: sha256_hex(b"patch-u1"),
                assumptions_sha256: sha256_hex(b"axioms:[]"),
                parent_receipts_merkle_root: sha256_hex(b"root"),
                local_verified: true,
                axioms_used: vec![],
                sorry_or_admit_count: 0,
                boundary_restrictions: right_restrictions,
            },
        ],
        overlap_compatibilities: vec![],
        cocycle_coherences: vec![],
        require_explicit_compatibility: false,
        require_triple_cocycle: false,
    };

    let mut sheaf_bundle = lean4_bundle.clone();
    sheaf_bundle.candidate_id = "cand-sheaf-obstruction".into();
    sheaf_bundle.horn_cover = Some(cover);
    let d_sheaf = AcceptanceBoundary::evaluate(&sheaf_bundle, &trust_root);
    assert_eq!(d_sheaf.verdict, EpistemicVerdict::Contradicted);
    assert_eq!(
        d_sheaf.obstruction_kind.as_deref(),
        Some(SHEAF_OVERLAP_OBSTRUCTION)
    );
    println!(
        "[3] Sheaf overlap disagreement -> {:?} (obstruction={:?})",
        d_sheaf.verdict, d_sheaf.obstruction_kind
    );

    // 4. Verifier-evolution trust boundary rejects unauthorized self-mutation and accepts steward-signed increment.
    let mut next_root = trust_root.clone();
    next_root.version = 2;
    next_root
        .pinned_kernels
        .insert(ProofKernel::Lean4, "4.17.0".into());
    next_root.root_sha256 = next_root.compute_canonical_digest();

    let unauthorized = VerifierUpdateProposal {
        proposer_kind: ProposerKind::AutonomousModel,
        proposer_id: "satori-self-edit".into(),
        base_version: 1,
        proposed_root: next_root.clone(),
        mutates_acceptance_criteria: true,
        rfc_diff_ref: Some("HIP-1519#v2".into()),
        preservation_proof_hash: Some(sha256_hex(b"preservation-proof")),
        independent_audit_passed: true,
        regression_suite_passed: true,
        rollback_snapshot_hash: Some(sha256_hex(b"rollback-v1")),
        human_authorizations: vec![],
    };
    let rejected = VerifierEvolutionBoundary::evaluate_update(&trust_root, &unauthorized);
    assert!(rejected.is_err());
    println!("[4] Unauthorized self-mutation -> rejected: {}", rejected.unwrap_err());

    let mut authorized = unauthorized;
    authorized.proposer_kind = ProposerKind::HumanSteward;
    authorized.proposer_id = "did:hanzo:steward:alice".into();
    authorized.human_authorizations = vec![HumanAuthorizationToken::sign_mldsa65(
        "did:hanzo:steward:alice",
        2,
        next_root.root_sha256.clone(),
        &alice_seed,
    )
    .expect("steward signing")];
    let evolved = VerifierEvolutionBoundary::evaluate_update(&trust_root, &authorized)
        .expect("authorized trust root evolution must succeed");
    println!(
        "[5] Steward-authorized trust root evolution -> v{} ({})",
        evolved.version,
        &evolved.root_sha256[..16]
    );

    let kai_req = WitnessVerificationRecipe::build_request(&sheaf_bundle, &evolved);
    assert_eq!(kai_req["state"]["execution_verified"], false);
    assert_eq!(kai_req["state"]["kernel_override_permitted"], false);
    println!(
        "[6] Built Kai /v1/decisions witness payload (questions={})",
        kai_req["questions"].as_object().map_or(0, |m| m.len())
    );
}
