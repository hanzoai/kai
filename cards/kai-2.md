---
language:
- en
- zh
- es
- fr
- de
- ja
- ko
- ru
- ar
- pt
- it
- hi
license: proprietary
library_name: hanzo
pipeline_tag: feature-extraction
tags:
- decision-intelligence
- kai-2
- structured-prediction
- calibrated-probabilities
- abstention
- agentic-ai
- api-only
metrics:
- accuracy
- typed_response_validity
model-index:
- name: hanzoai/kai-2
  results:
  - task:
      type: structured-decision
      name: Live Jin 2 + Kai 2 Held-Out Real Trajectories
    metrics:
    - type: accuracy
      value: 0.900
      name: Accuracy (with Conservative Abstention)
    - type: validity
      value: 1.000
      name: Valid Typed Response Rate (20/20)
---

# Kai 2 (`kai-2` / `kai-2.0`): Typed Decision Intelligence — Model Card

> **Open API & Embedded C ABI Runtime · Weights Proprietary (Not Distributed)**  
> **Kai 2** is Hanzo AI Research's second-generation typed decision intelligence model over explicit evidence. It is served via `POST https://api.hanzo.ai/v1/decisions` and through the embedded native C ABI runtime (`hanzod`). Unlike **Zen** open-weight models co-developed with **Zoo Labs Foundation (501(c)(3))**, Kai 2 weights are proprietary and not distributed. For an open-weight encoder baseline, see [`cards/kai-1-multilingual.md`](./kai-1-multilingual.md) (Apache 2.0).

---

## 1. Model Overview

Kai 2 evaluates caller-supplied evidence and emits typed, calibrated decision distributions with explicit abstention—writing zero prose and avoiding autoregressive token sampling.

- **Identifiers:** `kai-2`, `kai-2.0`
- **Hosted Endpoint:** `POST https://api.hanzo.ai/v1/decisions`
- **Embedded Runtime:** Native C ABI (`hanzod`) for low-latency in-process and local daemon evaluation
- **Authentication:** Hanzo IAM (`https://hanzo.id`) or scoped API keys (`HANZO_API_KEY`; no static admin tokens)
- **Decision Primitives:**
  - **`choice`** — Calibrated categorical distribution over discrete caller-declared options, supporting explicit abstention labels (e.g., `__jin_abstain__`)
  - **`score`** — Calibrated ordinal distribution over monotonic levels
  - **`noul`** — Calibrated Bernoulli probability $P(\text{true})$ over binary predicates
- **Licensing:** Open API & wire contract; model weights proprietary (in contrast to Apache 2.0 open-weight **Zen** models under Zoo Labs Foundation)

---

## 2. Role in the Hanzo Cognitive Stack

Kai 2 is the decision layer within the five-pillar Hanzo cognitive stack (**Enso 1 · Zen 1–7 · Kai 1–2 · Jin 2 · Sekai 1**):

| Pillar | Role | Relationship to Kai 2 |
|---|---|---|
| **Kai 1–2** ([`hanzoai/kai`](https://github.com/hanzoai/kai)) | Calibrated typed decisions over explicit evidence (`choice`, `score`, `noul`, abstention) | Production API (`POST /v1/decisions`) & embedded C ABI (`hanzod`) |
| **Jin 2** ([`hanzoai/jin`](https://github.com/hanzoai/jin)) | Bounded one-step predictive latent dynamics (successor to Jin 1 I-JEPA / Saccade-JEPA) | Emits `hanzo.jin.kai_request` payloads with mandatory `__jin_abstain__` and `execution_verified: false` |
| **Enso 1** ([`hanzoai/enso`](https://github.com/hanzoai/enso)) | Learned per-request adaptive routing & fan-out synthesis | Uses Kai decision margins and confidence gates; never delegated execution authority |
| **Zen 1–7** ([`hanzoai/zen7`](https://github.com/hanzoai/zen7)) | Open-weight generative reasoning, coding, multimodal & edge models (Apache 2.0, with Zoo Labs Foundation) | Generates text, code, and tool plans; Kai supplies structured gating without prose |
| **Sekai 1** ([`hanzo.ai/satori`](https://hanzo.ai/satori)) | Spatial world-state runtime | Planned **Jin 2 → Sekai 1** spatial world-state integration (**roadmap**) |

---

## 3. Verified Live Integration Receipt (Jin 2 + Kai 2)

Measured on held-out real Hanzo agent trajectories using the live `hanzo.jin.kai_request` contract (`schemas/jin-kai-decision-request.v1.schema.json` in [`hanzoai/jin`](https://github.com/hanzoai/jin)) with mandatory `__jin_abstain__` option and `execution_verified: false`:

| Evaluation | Metric | Measured Result | Epistemic Status |
|---|---|---|---|
| **Live Jin 2 → Kai 2 (`hanzo.jin.kai_request`)** | Valid Typed Response Rate | **20 / 20 (100.0%)** | **VERIFIED** (held-out real Hanzo trajectories) |
| **Live Jin 2 → Kai 2 (`hanzo.jin.kai_request`)** | Accuracy (with conservative abstention) | **90.0%** | **VERIFIED** (held-out real Hanzo trajectories) |
| **Safety Contract Enforcement** | Reserved `__jin_abstain__` & `execution_verified: false` | **Enforced** | **VERIFIED** (fail-closed contract) |

*Note: Broader multi-suite public benchmark tables (Decision Index, calibration/ECE, and latency profiles across CPU/GPU/C ABI targets) and release-pinned SHA-256 weight digests will be added here only after independent verification receipts are published.*

---

## 4. Epistemic Boundaries, Limitations & Roadmap

- **No execution authority (`execution_verified: false`):** A Kai 2 decision or probability distribution never authorizes or verifies action execution. Deterministic permission checks, IAM boundaries, and sandbox/policy gates remain strictly outside Kai 2.
- **Abstention over forced guesses:** When supplied evidence is ambiguous or insufficient, callers should include an explicit abstention option (such as `__jin_abstain__`) and route abstentions to deterministic fallbacks or human review.
- **No prose generation:** Kai 2 is not a chat or text-generation model. Use **Enso 1** or **Zen 7** for generative tasks.
- **Evidence-bounded judgment:** Calibration holds only over the explicit state and criteria passed in the request; unobserved context cannot be inferred.
- **Roadmap:**
  - Public multi-suite Kai 2 benchmark receipts and general-availability cryptographic digest pinning.
  - Planned **Jin 2 → Sekai 1** spatial world-state integration feeding structured spatial state summaries into typed Kai 2 checks (**roadmap / planned**, not yet deployed).

---

## 5. Related Resources

- **White Papers:**
  - **Kai 2 White Paper:** [github.com/hanzoai/papers/blob/main/kai/kai2.pdf](https://github.com/hanzoai/papers/blob/main/kai/kai2.pdf) · [papers.hanzo.ai](https://papers.hanzo.ai)
  - **Kai 1 White Paper:** [github.com/hanzoai/papers/blob/main/kai/kai.pdf](https://github.com/hanzoai/papers/blob/main/kai/kai.pdf)
- **Family Index:** [`MODEL_CARD.md`](../MODEL_CARD.md) · [`README.md`](../README.md)
- **Hanzo API & Docs:** [api.hanzo.ai](https://api.hanzo.ai) · [docs.hanzo.ai/docs/decisions](https://docs.hanzo.ai/docs/decisions)
- **Sibling Model Cards:** [Enso 1 (`hanzoai/enso`)](https://github.com/hanzoai/enso/blob/main/MODEL_CARD.md) · [Jin 2 (`hanzoai/jin`)](https://github.com/hanzoai/jin/blob/main/MODEL_CARD.md) · [Zen 7 (`hanzoai/zen7`)](https://github.com/hanzoai/zen7/blob/main/MODEL_CARD.md)
