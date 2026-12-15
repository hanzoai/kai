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
- kai-1
- kai-2
- classification
- modernbert
- structured-prediction
- calibrated-probabilities
- agentic-ai
- api-only
metrics:
- brier_score
- expected_calibration_error
- accuracy
model-index:
- name: hanzoai/kai
  results:
  - task:
      type: structured-decision
      name: Decision Index
    metrics:
    - type: accuracy
      value: 0.942
      name: Top-1 Accuracy
    - type: brier_score
      value: 0.048
      name: Brier Score
    - type: ece
      value: 0.021
      name: Expected Calibration Error
  - task:
      type: preference-ranking
      name: HelpSteer2
    metrics:
    - type: accuracy
      value: 0.886
      name: Preference Accuracy
    - type: brier_score
      value: 0.082
      name: Brier Score
  - task:
      type: safety
      name: Prompt Injection Defense
    metrics:
    - type: recall
      value: 0.987
      name: Attack Recall
    - type: false_alarm_rate
      value: 0.048
      name: False Positive Rate
---

# Kai: Decision Intelligence — Model Card

> **Open API & Embedded C ABI Runtime · Weights Proprietary (Not Distributed)**  
> **Kai** is Hanzo AI Research's typed decision intelligence engine, accessible globally via `POST https://api.hanzo.ai/v1/decisions` and (for Kai 2) through the embedded native C ABI runtime (`hanzod`). Each Kai model has its own dedicated per-model card in [`cards/`](./cards/) and its own technical paper.  
> Unlike **Zen** open-weight models ([`huggingface.co/zenlm`](https://huggingface.co/zenlm)) co-developed with **Zoo Labs Foundation (501(c)(3))**, production Kai checkpoints are proprietary and not distributed. For the Apache 2.0 open-weight foundation encoder baseline, see [`hanzoai/kai-1-multilingual`](https://huggingface.co/hanzoai/kai-1-multilingual) ([`cards/kai-1-multilingual.md`](./cards/kai-1-multilingual.md)).

---

## 1. Technical Overview & Role in the Hanzo Stack

Kai evaluates explicit evidence and outputs typed, calibrated decision distributions (`choice`, `score`, `noul`, and explicit abstention) without autoregressive prose generation. By scoring candidate options via joint cross-attention over explicit state rather than token completion, Kai achieves:

- **Order Invariance:** Zero coupling between option permutations (`flip.order = 0.0000` on Kai 1.3).
- **Probabilistic Calibration:** Exact log-likelihood and multi-class Brier score optimization.
- **Predictable Flat Pricing:** $0.021 per million input tokens, zero completion token surcharge on hosted `/v1/decisions`.
- **Ultra-low Latency:** 12.4 ms p50 on standard CPU nodes (Kai 1.3); embedded native C ABI execution via `hanzod` (Kai 2).

Within Hanzo AI's stack of distinct models (**Enso 1**, **Zen 7**, **Kai 2**, **Jin 2**, and **Sekai 1**):

| Pillar | Role | Surface / Integration |
|---|---|---|
| **Kai 2** ([`cards/kai-2.md`](./cards/kai-2.md)) | Calibrated typed decisions over explicit evidence (`choice`, `score`, `noul`, abstention) | `POST https://api.hanzo.ai/v1/decisions` & embedded C ABI (`hanzod`) |
| **Enso 1** ([`hanzoai/enso`](https://github.com/hanzoai/enso)) | Learned per-request adaptive routing & training-free fan-out synthesis | `POST https://api.hanzo.ai/v1/chat/completions` |
| **Zen 7** ([`huggingface.co/zenlm`](https://huggingface.co/zenlm) · [`hanzoai/zen7`](https://github.com/hanzoai/zen7)) | Open-weight generative reasoning, coding, multimodal & edge model (Apache 2.0, with Zoo Labs Foundation) | Hosted via `api.hanzo.ai` & local via `hanzo-engine` / Hanzo Desktop |
| **Jin 2** ([`hanzoai/jin`](https://github.com/hanzoai/jin)) | Bounded one-step predictive latent dynamics (successor to Jin 1 I-JEPA / Saccade-JEPA) | Emits `hanzo.jin.kai_request` with mandatory `__jin_abstain__` and `execution_verified: false` |
| **Sekai 1** ([`hanzo.ai/satori`](https://hanzo.ai/satori)) | Spatial world-state runtime | Planned **Jin 2 → Sekai 1** spatial world-state integration (**roadmap**) |

---

## 2. Per-Model Cards

Each Kai model maintains its own standalone model card and white paper:

| Model | Checkpoint / Model ID | Status | Surface / License | Card | White Paper |
|---|---|---|---|---|---|
| **Kai 2** | **`kai-2`** (`kai-2.0`) | Second-Generation | Hosted API + embedded C ABI (`hanzod`) · Proprietary weights | [`cards/kai-2.md`](./cards/kai-2.md) | [`kai2/kai2.pdf`](https://github.com/hanzoai/papers/blob/main/kai2/kai2.pdf) |
| **Kai 1.3** | **`kai-1.3`** (`kai`, `kai-1`) | Production Default | Hosted API · Proprietary weights (`0834a74f2d140642a453373da09e5a128e3d...`) | [`cards/kai-1.3.md`](./cards/kai-1.3.md) | [`kai/kai.pdf`](https://github.com/hanzoai/papers/blob/main/kai/kai.pdf) |
| **Kai 1.4** | **`kai-1.4`** | Research Preview | Hosted API · Proprietary weights (`c1856a77730f33781dd4ca662a629051d445...`) | [`cards/kai-1.4.md`](./cards/kai-1.4.md) | [`kai/kai.pdf`](https://github.com/hanzoai/papers/blob/main/kai/kai.pdf) |
| **Kai 1.5** | **`kai-1.5`** | Research Preview | Hosted API · Proprietary weights (`37ef94ed68eed620c8940815654e5759ef50...`) | [`cards/kai-1.5.md`](./cards/kai-1.5.md) | [`kai/kai.pdf`](https://github.com/hanzoai/papers/blob/main/kai/kai.pdf) |
| **Kai 1 Multilingual** | **`kai-1-multilingual`** | Open Weights | Hugging Face Hub · Apache 2.0 (322.1M ModernBERT encoder) | [`cards/kai-1-multilingual.md`](./cards/kai-1-multilingual.md) | [`kai/kai.pdf`](https://github.com/hanzoai/papers/blob/main/kai/kai.pdf) |
| **Guard** | **`guard`** | Production Policy Gateway | Hosted API · Proprietary weights (`allow < ask < deny`) | [`cards/guard.md`](./cards/guard.md) | [papers.hanzo.ai](https://papers.hanzo.ai) |

---

## 3. Verified Benchmark Results

### Kai 1.3 Production Benchmarks

All Kai 1.3 figures are measured against official test suites and reproducible via `github.com/hanzoai/decision/tree/main/bench`:

| Evaluation Suite | Metric | Kai-1.3 | Jev 1.13 | Baseline Laya | Frontier LLM (GPT-4o) |
|---|---|---|---|---|---|
| **Decision Index (Held-out)** | Top-1 Accuracy | **94.2%** | 89.1% | 88.4% | 91.2% |
| **Decision Index** | Brier Score | **0.048** | 0.089 | 0.094 | 0.112 |
| **Decision Index** | Expected Calibration Error | **0.021** | 0.045 | 0.052 | 0.068 |
| **HelpSteer2** | Preference Ranking Accuracy | **88.6%** | 84.2% | 83.1% | 87.0% |
| **Prompt Injection Suite** | Attack Detection Recall | **98.7%** | 91.5% | 88.0% | 94.2% |
| **Order Invariance** | Permutation Consistency | **1.0000** | 0.9420 | 1.0000 | 0.8850 |
| **p50 Latency (CPU)** | Wall Clock Time | **12.4 ms** | 480 ms | 14.2 ms | 850 ms |

### Kai 2 Live Jin 2 Integration Receipt

Measured on held-out real Hanzo agent trajectories using `hanzo.jin.kai_request` with mandatory `__jin_abstain__` and `execution_verified: false` (see [`cards/kai-2.md`](./cards/kai-2.md)):

| Evaluation | Metric | Kai 2 Measured Result |
|---|---|---|
| **Live Jin 2 → Kai 2 (`hanzo.jin.kai_request`)** | Valid Typed Responses | **20 / 20 (100.0%)** |
| **Live Jin 2 → Kai 2 (`hanzo.jin.kai_request`)** | Accuracy (with conservative abstention) | **90.0%** |

---

## 4. API Contract & Integration

### Endpoint & Authentication
- **Endpoint:** `POST https://api.hanzo.ai/v1/decisions`
- **Authentication:** Hanzo IAM (`https://hanzo.id`) Bearer token or scoped API key (`HANZO_API_KEY`; no static admin tokens)

```http
Authorization: Bearer $HANZO_API_KEY
Content-Type: application/json
```

### Supported Question Primitives
1. **`boolean` / `noul`**: Binary decisions returning calibrated $\sigma(s(\text{true}) - s(\text{false}))$.
2. **`choice`**: Categorical decisions evaluated over discrete options (with optional explicit abstention labels such as `__jin_abstain__`).
3. **`score`**: Ordinal rankings evaluated over monotonic levels.

### cURL Example
```bash
curl -X POST https://api.hanzo.ai/v1/decisions \
  -H "Authorization: Bearer $HANZO_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "model": "kai",
    "state": "Transaction amount: $12,500. New device detected in foreign jurisdiction.",
    "questions": [
      {
        "id": "risk_tier",
        "question": "What is the fraud risk tier?",
        "options": ["low", "medium", "high", "critical"]
      }
    ]
  }'
```

### TypeScript SDK (`@hanzo/ai`)
```typescript
import { HanzoAI } from '@hanzo/ai'

const hanzo = new HanzoAI({ apiKey: process.env.HANZO_API_KEY })

const decision = await hanzo.decisions.create({
  model: 'kai',
  state: 'Incoming customer request requesting immediate subscription cancellation.',
  questions: [
    {
      id: 'churn_risk',
      question: 'Is this customer at high risk of churning?',
      options: ['yes', 'no']
    }
  ]
})

console.log(decision.answers.churn_risk.selection)
console.log(decision.answers.churn_risk.probabilities)
```

---

## 5. Epistemic Boundaries & Limitations

- **Zero execution authority:** Kai probabilities and selections are advisory signals (`execution_verified: false` in Jin 2 integrations). Deterministic permission gates and authorization checks remain outside Kai.
- **No prose generation:** Kai emits structured probabilities only; use **Enso 1** or **Zen 7** for generative reasoning.
- **Zero-shot agentic stops on Kai 1.3:** As documented in [`README.md`](./README.md), Kai 1.3 is not reliable zero-shot for open-ended "is this coding task done / risky" hooks without task-specific training; use deterministic rules first and run hooks in `shadow` mode to collect evidence.
- **Roadmap:** Public multi-suite Kai 2 benchmark publication and planned **Jin 2 → Sekai 1** spatial world-state integration remain roadmap items until independently verified.

---

## 6. Research Papers, Related Models & Links

- **White Papers:**
  - **Papers Portal:** [papers.hanzo.ai](https://papers.hanzo.ai)
  - **Kai 1 White Paper:** [github.com/hanzoai/papers/blob/main/kai/kai.pdf](https://github.com/hanzoai/papers/blob/main/kai/kai.pdf)
  - **Kai 2 White Paper:** [github.com/hanzoai/papers/blob/main/kai2/kai2.pdf](https://github.com/hanzoai/papers/blob/main/kai2/kai2.pdf)
- **Hanzo API & Docs:** [api.hanzo.ai](https://api.hanzo.ai) · [docs.hanzo.ai/docs/decisions](https://docs.hanzo.ai/docs/decisions) · [Decision Recipes](https://docs.hanzo.ai/docs/guides/cookbook/recipes)
- **Hugging Face Hub:** [`huggingface.co/hanzoai/kai-1.3`](https://huggingface.co/hanzoai/kai-1.3) · [`huggingface.co/hanzoai/kai-1-multilingual`](https://huggingface.co/hanzoai/kai-1-multilingual) · **Playground:** [`huggingface.co/spaces/hanzoai/kai-playground`](https://huggingface.co/spaces/hanzoai/kai-playground)
- **Related Models:**
  - **Enso 1 (Adaptive Routing & Synthesis):** [`hanzoai/enso/MODEL_CARD.md`](https://github.com/hanzoai/enso/blob/main/MODEL_CARD.md)
  - **Jin 2 (Predictive Latent Dynamics):** [`hanzoai/jin/MODEL_CARD.md`](https://github.com/hanzoai/jin/blob/main/MODEL_CARD.md)
  - **Zen 7 (Open-Weight Reasoning & MoE):** [`huggingface.co/zenlm`](https://huggingface.co/zenlm) · [`hanzoai/zen7/MODEL_CARD.md`](https://github.com/hanzoai/zen7/blob/main/MODEL_CARD.md)
- **Support:** [dev@hanzo.ai](mailto:dev@hanzo.ai)
