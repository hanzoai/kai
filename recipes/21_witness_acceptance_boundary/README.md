# Witness Acceptance Boundary (`HIP-1519` · `ZIP-0903..0909`)

Native obstruction-aware decision verification and local-to-global sheaf-descent acceptance gating for Satori and Zoo open-network witness artifacts.

## Guarantees Enforced in Pure Rust (`recipes/rust/src/witness.rs`)

1. **6-Verdict Epistemic Classification (`EpistemicVerdict`)**:
   - `FormallyVerified`, `EmpiricallySupported`, `Unverified`, `Contradicted`, `OutsideFormalModel`, `RequiresHumanReview`.
   - Neural plausibility from Kai or any generative model is **never** promoted to `FormallyVerified` without an independent **Lean 4**, **Z3**, **Cubical Agda**, or **Rocq** proof receipt hash pinned to the active `TrustRoot` and passing a strict zero-axiom / zero-`sorry` check.
2. **Sheaf-Descent Evidence Gluing (`ZIP-0906` / `HIP-1519` §2.2)**:
   - Verifies local patch witnesses across a distributed `HornCover`, checks pairwise restriction agreement on every overlap $U_{ij}$ (plus optional compatibility $c_{ij}$ and triple-overlap cocycle coherence $\alpha_{ijk}$), and fails closed with `sheaf_overlap_obstruction` / `sheaf_cocycle_obstruction` while preserving contributor attribution (`ZIP-0903`).
3. **Verifier-Evolution Trust Boundary (`HIP-1519` / `HIP-1518` §4.3)**:
   - Rejects any self-proposed update mutating acceptance criteria or the trust root without an explicit monotonic versioned trust-root increment, all mandatory evolution gates, and cryptographically bound human steward authorization token(s).

## Run Offline Verification (Pure Rust)

```bash
cargo test --manifest-path recipes/rust/Cargo.toml
cargo run --manifest-path recipes/rust/Cargo.toml --example witness_boundary
```
