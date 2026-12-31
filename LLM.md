# LLM.md — Kai cookbook

## Overview
The public cookbook for **Kai**, Hanzo AI's decision model: runnable examples in
curl, Python, TypeScript, Go and Rust, and 18 recipes that each check Kai's answer
on their own input. Kai answers typed questions with probabilities over the
declared answers and writes no text (`usage.output_tokens` is 0).

Facts below were measured against production on 2026-10-09 (`routing.checkpoint`
`kai-1.2`, weights SHA-256 `0834a74f…`, calibration `cal_e23c27a1f768bff7`, CPU).

## Models
- `kai` and `hanzo/kai`: the same model. Other spellings (`hanzoai/kai-1`, `kai-1`,
  `kai-1-agent`, `kai-1-multilingual`, `jev`) answer 400 `unknown model`.
- `typesafe/jev-1.13` (also `~typesafe/jev-latest`): TypeSafe's model on the same
  endpoint and wire format. `KAI_MODEL` switches every example and recipe to it.
- Price (`/v1/models`): kai $0.021 per million input tokens, Jev $0.042, output free.

## Wire API
- `POST https://api.hanzo.ai/v1/decisions`, `Authorization: Bearer <HANZO_API_KEY>`.
- Request: `{"model", "state", "questions": {"<name>": {"type", "instructions", "criteria"}}}`.
  `state` is a string, object or array. An unknown top-level field answers 400, an
  unknown question field 422.
- `choice`: `criteria` is an object (option → description) or a list of options.
  Answer: `choice`, `probabilities`, `answer_confidence`, `confidence`.
- `score`: `criteria` is the ordered list of levels, lowest first (`levels` → 422).
  Answer: `score` (expected level index), `legend`, `probabilities` keyed "0".."n-1",
  `answer_confidence`, `confidence`.
- `noul`: Answer: `noul` = P(true). There is no `action` field.
- `boolean` is also accepted and answers `probability`; the cookbook does not use it.
- `answer_confidence` is the top probability; `confidence` = (p − 1/n) / (1 − 1/n).
- Response: `id`, `model`, `provider`, `answers`, `usage`, `routing` (`backend`,
  `checkpoint`, `sha256`, `calibration`, `device`, `trained`, `extrapolated`, `reason`),
  `state_hash`, `latency_ms`.

## Limits
- Up to 100 questions per request; 101 → 422.
- Trained at 1,024 tokens of state per question (`routing.trained`). Longer state is
  accepted with `routing.extrapolated: true` and is unreliable: at 3,982 tokens one fact
  read 0.985 at the start, 0.663 in the middle, 0.507 at the end.
- One three-option question: 29–349 ms server time over 70 calls, 0.3–0.6 s round trip.
  100 questions in one request: 13.9 s.

## SDKs (8.5.704 on PyPI and npm; pinned in requirements.txt and package.json)
- Python: `from hanzoai.cloud import ApiClient, Configuration`, `from hanzoai.cloud.api import AiApi`,
  `from hanzoai.cloud.models.ai_decisions_request import AiDecisionsRequest`;
  `AiApi(ApiClient(Configuration(access_token=key))).post_decisions(AiDecisionsRequest.from_dict(body))`.
  Builds every shape (choice with object or list criteria, score, noul). There is no `from hanzoai import Hanzo`.
- TypeScript: `new AiApi(new Configuration({ accessToken })).postDecisions({ aiDecisionsRequest: body })`
  returns an axios response (`.data`). No default export and no `Hanzo` class. The axios
  error object holds the request's Authorization header, so every TS file rethrows only
  status and body.
- Go: `github.com/hanzoai/go-sdk/v8` v8.5.623 has `AiAPI.PostDecisions`, but its decoder
  refuses a choice with object criteria (oneOf matches twice) and its typed form wraps
  state and instructions in `AiDecisionSidesFalse`. `examples/go` uses net/http.
- Rust: `hanzo-client` 8.5.156 (newest on crates.io) has no `/v1/decisions`. `examples/rust`
  uses reqwest with rustls.

## Layout
- `examples/{curl,python,typescript,go,rust,csharp}`: one call each; they pass when they answer.
- `examples/vbscript/choice.vbs`: one call through Windows Script Host; Windows-only, no build step.
- `examples/godot/`: a Kai Duel. `scripts/duel.gd` holds only rules, `scripts/kai_client.gd`
  only HTTP and response validation, `scripts/main.gd` only UI and round flow. One request
  carries both `p1_move` and `p2_move`. Offline rule and JSON tests run with
  `godot --headless --path examples/godot --script tests/test_duel.gd`.
- `recipes/NN_name/`: `request.json` (the call), `expect.json` (checked answers: a list of
  acceptable options for choice, of level indices for score, a boolean for noul; a question
  absent from it has no obvious answer and is printed only), `run.py`, `run.ts` (identical
  across recipes), `README.md` (its request and checked answers copy the two JSON files).
- `recipes/21_witness_acceptance_boundary/` + `recipes/rust/src/witness.rs`: pure-Rust
  obstruction-aware Kai witness verifier (`HIP-1519`, `HIP-1518` §1.7/§4.3/§4.4,
  `ZIP-0903..0909`). Enforces the 6-verdict `EpistemicVerdict` policy (never promoting neural
  plausibility to `FormallyVerified` without a pinned Lean 4 / Z3 / Cubical Agda / Rocq proof
  receipt hash + zero-axiom check), `ZIP-0906` sheaf-descent overlap & cocycle gluing checks
  (failing closed on `sheaf_overlap_obstruction`), and the `HIP-1519` verifier-evolution trust
  boundary (rejecting self-proposed trust-root mutations without monotonic version increment +
  human steward authorization tokens). Runs offline via `cargo test --manifest-path recipes/rust/Cargo.toml`.
- `examples/claude-code/`: a Claude Code plugin (`.claude-plugin/plugin.json`, `hooks/hooks.json`,
  `hooks/kai.mjs`, `skills/kai/SKILL.md`). `.claude-plugin/marketplace.json` at the root makes
  the repo the marketplace `kai` (`/plugin install kai@kai`), not `hanzo`, so it cannot collide
  with another Hanzo marketplace a user holds (Claude Code keeps one marketplace per name).
  One dependency-free Node file runs a `Stop` hook (send back an unverified "done") and a
  `PreToolUse` hook (ask before an action that cannot be undone). Rules in code decide first;
  Kai only tightens; the hooks fail open and never allow; the default mode `shadow` logs and
  changes nothing; `on` acts. Options reach the hook as `CLAUDE_PLUGIN_OPTION_HANZO_API_KEY` and
  `CLAUDE_PLUGIN_OPTION_MODE` (keys uppercased); a hand install sets `HANZO_API_KEY` and
  `KAI_HOOK_MODE`. Log: `~/.hanzo/kai-hook/decisions.jsonl` (0700/0600), numbers and verdicts
  only. A state sent to Kai is at most 3,000 characters of JSON, redacted; only the
  transcript's last 8 MiB is read. `test/kai.test.mjs` runs it offline against a loopback
  stand-in (`node --test`); `claude plugin validate examples/claude-code` and `claude plugin
  validate .` pass. kai-1.2 reads "done", "verified" and "risky" near chance, so `on` is not
  recommended until a trained version ships (README, Claude Code plugin).
- `test.sh`: runs everything live, prints `<language>: N passed, M failed`, exits 1 on any failure.
  The plugin's tests run offline in it, with an environment built by the test, never the key.
- `hanzo.yml` + `.github/workflows/cicd.yml`: hanzoai/ci runs `test.sh` on our runners on push,
  pull request and daily, with the key read from KMS `/ci/kai` `HANZO_API_KEY` (prod).
- `SUBMIT.md`: the systemonemodels.org "List an example" form contents.

## Results (2026-10-09)
- Examples: curl 4/4, Python 4/4, TypeScript 4/4, Go 1/1, Rust 1/1 run.
- Recipes on kai: 6 of 18 pass in Python and in TypeScript (01, 06, 09, 11, 16, 17).
  Kai answers deterministically: the same request gives the same probabilities.
