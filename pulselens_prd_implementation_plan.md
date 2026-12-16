# Product Requirements Document (PRD): PulseLens — Impact Intelligence Co-Pilot

## 1. Executive Summary & Problem Statement
NGO programme teams collect valuable operational data, but it remains fragmented across spreadsheets, WhatsApp groups, and unstructured field notes, only coming together when an annual funder report is due.

**PulseLens** is an AWS-hosted **Impact Intelligence** web application built for non-technical NGO programme managers. Instead of waiting for end-of-year evaluations, a programme manager uploads their tracking spreadsheet and pastes raw WhatsApp facilitator updates to immediately spot **outcome divergences** (e.g., enrollment rising while learning outcomes drop), uncover **root causes** cited directly from field notes, and surface **missing data gaps** without hallucinating impact.

---

## 2. Target User & Design Principles
* **Primary Persona:** Programme Manager / Field Coordinator at a mid-sized Indian grassroots NGO (comfortable with Excel and WhatsApp, non-technical).
* **Core Product Rules:**
  * **Deterministic Math, AI Reasoning:** Code computes every metric, percentage delta, and missing-data ratio. The LLM never calculates numbers—it only synthesizes verified stats alongside field notes.
  * **Zero Overclaiming:** If a center lacks sufficient assessment data, the system explicitly refuses to score its impact and raises a **Data Gap Warning**.
  * **Traceable Evidence:** Every AI insight must cite the exact CSV metric and the exact WhatsApp message (date + sender) that supports it.
  * **Zero-Friction Demo:** Include a 1-click **"Load Sample NGO Data"** button so reviewers can evaluate the full workflow in under 10 seconds.

---

## 3. Synthetic Dataset Design (Fictional NGO: *Udaan Literacy Foundation*)
To prove the intelligence engine works without using real personal information, pre-load synthetic 8-week data for an after-school reading programme across 5 centers in Pune (all names fictional):

| Center | Embedded Pattern | Deterministic Signal (CSV) | Root Cause Clue (WhatsApp Notes) | Expected PulseLens Output |
| :--- | :--- | :--- | :--- | :--- |
| **Kothrud** | **Divergence Anomaly** | Enrollment +38%, but avg. reading score **-12%** | *"44 kids showed up today, only 1 volunteer. Ran out of Level-2 workbooks."* | **Critical Alert:** Growth outpacing capacity; review session quality & materials. |
| **Hadapsar** | **Silent Drop-off** | Sessions held steady (16/16), attendance **-41%** in Weeks 6–8 | *"Heavy rain flooded lane near center; municipal school unit tests started."* | **Watch Alert:** Attendance drop linked to external weather/exam disruption. |
| **Baner** | **Data Gap Trap** | 62% of endline reading scores are `NULL` | *"Haven't finished testing batch B yet, will send next week."* | **Data Gap Warning:** Refuses to evaluate outcome; flags missing 62% endline data. |
| **Wakad** | **Positive Outlier** | Smallest cohort (22 kids), highest reading jump (**+42%**) | *"Tried 15-min peer-reading pairs this month—shy kids are reading aloud now."* | **Bright Spot:** Replicable peer-learning practice worth piloting at Kothrud. |
| **Shivajinagar** | **Healthy Baseline** | Attendance 86%, reading score +18% | *"Regular week, all assessments logged."* | **On Track:** Stable performance, no immediate intervention needed. |

---

## 4. Functional Requirements

### F1: Dual-Source Ingestion & 1-Click Sample Mode
* **CSV Upload:** Accepts structured programme metrics (`center_id`, `center_name`, `week`, `sessions_held`, `enrolled_students`, `avg_attendance`, `baseline_reading_score`, `endline_reading_score`, `assessments_completed`).
* **Field Notes Input:** Textarea or `.txt` upload accepting raw WhatsApp chat exports (`[DD/MM/YY, HH:MM] Facilitator Name: Message`).
* **Demo Button:** One-click loader that populates both inputs with the *Udaan Literacy Foundation* dataset.

### F2: Deterministic Anomaly & Gap Engine (Backend)
Before calling any LLM, the backend computes per-center metrics:
* `enrollment_delta_pct`: Change between Week 1–4 and Week 5–8.
* `attendance_rate_pct`: `avg_attendance / enrolled_students`.
* `outcome_delta_pct`: `(endline_reading_score - baseline_reading_score) / baseline_reading_score`.
* `data_completeness_pct`: `assessments_completed / enrolled_students`.
* **Rule Flags:**
  * `DATA_GAP`: Triggered if `data_completeness_pct < 75%` or `enrolled_students < 10`.
  * `DIVERGENCE_RISK`: Triggered if `enrollment_delta_pct >= +15%` AND `outcome_delta_pct <= 0%`.
  * `DROPOFF_RISK`: Triggered if `attendance_rate_pct` drops `>= 20%` over the last 3 weeks while sessions remain constant.
  * `POSITIVE_OUTLIER`: Triggered if `outcome_delta_pct >= +30%` AND `data_completeness_pct >= 80%`.

### F3: Grounded AI Intelligence & Decision Cards
The backend sends the computed JSON summary + filtered WhatsApp notes per center to the LLM with a strict JSON schema:
* **Decision Cards UI:** Plain-English cards grouped by priority (**Needs Attention**, **Data Gaps**, **Bright Spots**).
* Each card displays:
  1. **Headline** (e.g., *"Kothrud reach is up 38%, but reading scores fell 12%"*)
  2. **Likely Reason from Field Notes** (with expandable raw WhatsApp quote + timestamp)
  3. **Suggested Next Step** (concrete, operational action for a programme manager)
  4. **Confidence Badge** (`High`, `Medium`, `Insufficient Data`)

### F4: Explicit "Data Gaps & Limitations" Panel
A dedicated, non-collapsible panel at the top/side of the dashboard listing:
* Centers excluded from outcome claims due to missing endline scores.
* Weeks with missing WhatsApp updates.
* Exact prompt to the manager on what data to collect next before making a decision.

### F5: Grounded "Ask Your Programme" Q&A
A lightweight chat box where the programme manager can ask follow-up questions (e.g., *"Which center should I visit first this Friday and why?"* or *"How did Baner perform?"*).
* If asked about Baner, the AI must answer: *"I cannot confirm Baner's reading progress because 62% of endline assessments are still missing."*

---

## 5. Technical Architecture (100% AWS-Native, Free-Tier Friendly)

```text
[Next.js Frontend on AWS Amplify]
        │
        ├── POST /analyze (CSV + WhatsApp Notes)
        ▼
[AWS Lambda Function URL (Python 3.12)]
        ├── 1. Save raw files ───────────────► [Amazon S3]
        ├── 2. Run Deterministic Engine (Pure Python csv + statistics)
        ├── 3. Synthesize Insights ──────────► [Amazon Bedrock (Claude 3.5 Sonnet / Nova Pro)]
        └── 4. Store Run & Findings ─────────► [Amazon DynamoDB]
```

| Component | AWS Service | Why This Choice |
| :--- | :--- | :--- |
| **Frontend** | **AWS Amplify Hosting** | Native CI/CD from GitHub for Next.js (App Router, Tailwind CSS) with automatic HTTPS. |
| **Compute / API** | **AWS Lambda (Python 3.12)** + Function URL | Pure Python (`csv`, `statistics`, `re`) avoids heavy Pandas packaging, deploys in seconds, and runs within the 1M requests/month Free Tier. |
| **AI Reasoning** | **Amazon Bedrock** (`boto3`) | Keeps the entire architecture AWS-native with enterprise privacy (no training on NGO data). Use **Amazon Nova Pro** or **Claude 3.5 Sonnet**. *(Fallback: Gemini API key in Lambda env vars if Bedrock access isn't enabled yet.)* |
| **Database** | **Amazon DynamoDB** (On-Demand) | Stores analysis runs (`run_id`), deterministic stats, and AI JSON findings. 25 GB free forever, zero connection-pooling headaches. |
| **File Storage** | **Amazon S3** | Archives raw uploaded CSVs and WhatsApp logs with server-side encryption (SSE-S3). |

### Data Contracts

**DynamoDB Table (`PulseLensRuns`):**
* **Partition Key:** `run_id` (String, UUID)
* **Attributes:** `created_at`, `ngo_name`, `s3_csv_key`, `deterministic_metrics` (Map), `decision_cards` (List), `data_gaps` (List), `chat_history` (List).

**Strict LLM Output Schema (JSON):**
```json
{
  "executive_summary": "2-sentence plain-English overview of programme health.",
  "decision_cards": [
    {
      "center_name": "Kothrud",
      "category": "CRITICAL_DIVERGENCE | WATCH_DROPOFF | BRIGHT_SPOT | ON_TRACK",
      "headline": "Reach grew 38%, but reading scores dropped 12%",
      "verified_metrics": ["Enrollment: +38%", "Reading Score: -12%", "Data Completeness: 94%"],
      "field_evidence": [
        {
          "date": "2026-11-14",
          "sender": "Rohan (Facilitator)",
          "quote": "44 kids showed up today, only 1 volunteer. Ran out of Level-2 workbooks."
        }
      ],
      "recommended_action": "Split Kothrud into two batches or assign a second volunteer, and restock 25 Level-2 workbooks.",
      "confidence": "HIGH"
    }
  ],
  "data_gaps": [
    {
      "center_name": "Baner",
      "missing_metric": "Endline Reading Scores (62% missing)",
      "impact_on_analysis": "Outcome progress cannot be verified; excluded from performance ranking.",
      "next_step": "Follow up with Baner facilitator to complete Batch B assessments."
    }
  ]
}
```

---

## 6. Step-by-Step Implementation Plan (5-Hour Build Sprint)

### Phase 1: Synthetic Data & Deterministic Engine (60 mins)
1. Create `sample_data/udaan_metrics.csv` (40 rows: 5 centers × 8 weeks) and `sample_data/udaan_whatsapp.txt` (25–30 realistic facilitator messages with timestamps).
2. Write `backend/analyzer.py` in pure Python:
   * Parse CSV rows grouped by `center_name`.
   * Parse WhatsApp lines via regex into `{date, sender, center_mentioned, message}`.
   * Compute exact deltas, attendance rates, completeness ratios, and trigger rule flags (`DATA_GAP`, `DIVERGENCE_RISK`, `DROPOFF_RISK`, `POSITIVE_OUTLIER`).
3. Run unit tests locally to verify **Baner** triggers `DATA_GAP` and **Kothrud** triggers `DIVERGENCE_RISK`.

### Phase 2: AWS Infrastructure Setup (45 mins)
1. **S3:** Create bucket `pulselens-uploads-<unique-id>` with Block Public Access enabled.
2. **DynamoDB:** Create table `PulseLensRuns` with partition key `run_id` (String).
3. **IAM Role:** Create `PulseLensLambdaRole` with least-privilege permissions:
   * `s3:PutObject`, `s3:GetObject` on the uploads bucket.
   * `dynamodb:PutItem`, `dynamodb:GetItem`, `dynamodb:UpdateItem` on `PulseLensRuns`.
   * `bedrock:InvokeModel` on your chosen model ARN.
4. **Lambda:** Deploy Python 3.12 Lambda (`pulselens-api`) with a 60-second timeout, 512 MB memory, and a **Function URL** with CORS enabled for your Amplify domain.

### Phase 3: AI Orchestration & Guardrail Testing (45 mins)
1. Add `backend/llm_client.py` to invoke Bedrock (`converse` API) with `temperature=0.1` for deterministic JSON output.
2. Enforce anti-hallucination system prompt rules:
   * *"You may ONLY reference numbers present in `deterministic_metrics`."*
   * *"If a center has the `DATA_GAP` flag, you MUST place it in `data_gaps` and MUST NOT claim positive or negative learning impact."*
   * *"Every field_evidence quote must be copied verbatim from the provided WhatsApp log."*
3. Implement two endpoints inside Lambda:
   * `POST /analyze` — runs full pipeline, saves to DynamoDB, returns `run_id` + structured insights.
   * `POST /ask` — fetches `run_id` from DynamoDB and answers a follow-up question strictly grounded in that run's data.

### Phase 4: Next.js Frontend (90 mins)
1. Initialize Next.js (App Router, TypeScript, Tailwind CSS) with `lucide-react` and `recharts`.
2. Build 4 clean, non-technical views on a single workspace layout:
   * **Top Bar:** App title + **"Load Sample NGO Data"** button + **"Upload Custom Data"** modal.
   * **KPI Summary Strip:** Active Centers, Total Reach, Verified Outcome Trend, and **Data Health Score** (e.g., `82% Complete — 1 Center Flagged`).
   * **Decision Cards Grid:** Color-coded cards (Red = Divergence/Drop-off, Amber = Data Gap, Green = Bright Spot) with collapsible **"View Raw Evidence (CSV + WhatsApp)"** drawers.
   * **Ask Your Programme Drawer:** Suggested one-click questions (*"Why is Kothrud struggling?"*, *"Can we report Baner's results to funders?"*, *"What is Wakad doing differently?"*).

### Phase 5: AWS Amplify Deployment & Submission Prep (60 mins)
1. Push Next.js frontend to GitHub and connect to **AWS Amplify**; set `NEXT_PUBLIC_API_URL` to your Lambda Function URL.
2. Run a full end-to-end QA pass on the live Amplify URL (desktop + mobile viewport):
   * Test 1-click sample load.
   * Test custom CSV upload with intentionally missing values to prove the Data Gap guardrail works dynamically.
   * Test Q&A trap question (*"Did Baner's reading scores improve?"*).
3. Record a **2-minute screen recording** (Loom/OBS) walking through the live AWS URL, highlighting the Kothrud divergence, the Baner data-gap refusal, and the raw WhatsApp citations.
4. Write the **One-Page Note** (PDF/Doc, ≤1 page) covering the 5 required sections from the brief:
   * **Problem Understanding:** Why NGOs suffer from a gap between activity metrics and qualitative field reality.
   * **Approach:** Separating deterministic math (Python) from qualitative synthesis (Bedrock) to eliminate AI hallucination.
   * **Key Decisions & Assumptions:** Choosing explicit data-gap warnings over forced scores; using WhatsApp exports instead of requiring a new field-worker app.
   * **How AI Was Used:** Architecture design, synthetic dataset generation, code scaffolding, and runtime reasoning.
   * **What I'd Improve With More Time:** Direct WhatsApp Business Cloud API webhook ingestion, multi-language (Hindi/Marathi/Malayalam) voice-note transcription via Amazon Transcribe, and role-based access via Amazon Cognito.