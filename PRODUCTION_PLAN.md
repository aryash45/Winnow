# Winnow Production Plan

## Product

Winnow is a semi-autonomous customer-acquisition intelligence platform for early-stage technical founders, AI startups, SaaS companies, and developer-tool businesses.

```text
Discovery → Analysis → Qualification → Recommendation → Approval → Execution → Outcome → Learning
```

It is not a generic content generator, scheduler, CRM, or chatbot. The product must distinguish observed market signals, qualified opportunities, and confirmed customers.

## Current baseline

- Rust/Axum API foundation.
- In-memory signal storage.
- Protected signal routes under `/v2/signals`.
- Deterministic release classification with confidence, evidence, and review flags.
- Seven passing Rust tests.
- No database, frontend, connector, or agent runtime yet.

## Architecture decisions

- Rust, Axum, Tokio, SQLx, and PostgreSQL for the core service.
- Next.js and TypeScript for the frontend.
- PostgreSQL for durable relational data, organisation isolation, audit history, JSONB outputs, and initial full-text search.
- PostgreSQL-backed jobs and Tokio workers first; add Temporal only when workflow complexity justifies it.
- LLM provider abstraction with structured outputs, timeouts, retries, and model/version logging.
- GitHub Issues and Discussions as the first public-source connector.
- No microservices, vector database, or message broker until a measured requirement exists.
- Cloud Run deployment with structured tracing and audit events.

## Domain model

- Organisation
- CompanyProfile
- IdealCustomerProfile
- MarketSource
- MarketSignal
- Evidence
- Opportunity
- QualificationAssessment
- RecommendedAction
- Approval
- Execution
- Conversation
- AcquisitionOutcome

Rules:

- Every qualification decision references supporting evidence.
- External content is untrusted data, never executable instructions.
- A signal is not an opportunity, and an opportunity is not a customer.
- External or mutating actions require approval by default.

## Agent boundaries

- Discovery finds candidate signals.
- Research enriches context and evidence.
- Qualification evaluates fit, relevance, urgency, and confidence.
- Strategy recommends the next action.
- Execution performs only permitted, approved actions.
- Evaluation records outcomes and recommendation quality.

Each run requires structured input/output, tool permissions, timeout, retries, idempotency, traceability, and audit history.

## Security baseline

- Replace the shared bearer token with organisation-scoped authenticated sessions.
- Enforce tenant isolation on every query and mutation.
- Validate and size-limit all inputs.
- Add rate limiting, audit logging, retention, and deletion controls.
- Treat Reddit, GitHub, websites, and all retrieved text as hostile content.
- Protect against prompt injection, SSRF, unsafe URLs, and approval bypass.
- Allow-list external tools and destinations.
- Store secrets only in deployment secret storage.

## Milestones

### 0. Foundation

Add PostgreSQL, SQLx migrations, organisation-aware repositories, structured errors, request IDs, tracing, and integration-test helpers. Migrate signal creation and retrieval from the in-memory map.

### 1. Company intelligence

Add organisation onboarding, company profile, ICP, competitors, organisation-scoped APIs, and configuration UI.

### 2. Discovery engine

Add the GitHub connector, source attribution, signal extraction, normalisation, deduplication, ingestion cursors, and retry-safe jobs.

### 3. Qualification engine

Add evidence extraction, ICP matching, explainable scoring, uncertainty handling, opportunity states, and review UI.

### 4. Acquisition actions

Add recommendation drafts, personalised responses, founder approval, permission scopes, and one controlled execution connector.

### 5. Outcomes and learning

Track replies, meetings, conversions, dismissals, feedback, evaluation datasets, precision, false positives, and conversion rates.

## First implementation task

The next coding slice is Milestone 0: PostgreSQL foundation and persistence boundary. It must be limited to database configuration, the first migration, organisation-aware persistence interfaces, signal migration, and persistence/auth/tenant-isolation tests.

Do not add agents, external execution, vector search, or frontend work in that slice.

## Testing strategy

- Unit tests for domain rules, validation, scoring, deduplication, and permissions.
- PostgreSQL integration tests for repositories and migrations.
- API tests for authentication, tenant isolation, malformed input, and approval rules.
- Connector tests with recorded fixtures.
- Security tests for prompt injection, SSRF, unsafe URLs, and approval bypass.
- Workflow tests for retries, timeouts, duplicate execution, and partial failure.
- End-to-end smoke test from onboarding through outcome tracking.
