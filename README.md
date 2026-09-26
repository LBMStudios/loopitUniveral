# LOOPIT / CONEXA — EMBEDDED RECURRING BILLING ENGINE
### NATIVE DESKTOP SUBSCRIPTION AUTOMATION & CREDIT CARD CLEARING
`FINTECH & ENTERPRISE AUDIT` · `LBM STUDIOS ARCHIVE 05/06`

```text
┌─────────────────────────────────────────────────────────────────────────┐
│ CASE STUDY: 05/06                                                       │
│ PROJECT:    LOOPIT / CONEXA — AUTONOMOUS DESKTOP BILLING ENGINE         │
│ DOMAIN:     RECURRING DEBIT MANAGEMENT & CARD CLEARING LOTS             │
│ ROLE:       SYSTEMS ARCHITECT & DESKTOP PLATFORM ENGINEER               │
│ STACK:      TAURI 2 · RUST · ANGULAR 21 (SIGNALS) · SQLITE · AES-256-GCM│
│ STATUS:     ZERO-SERVER NATIVE DESKTOP ARCHITECTURE                     │
└─────────────────────────────────────────────────────────────────────────┘
```

---

## 01 // ARCHITECTURAL ESSENCE & SECURITY DESIGN

**LoopIT (Conexa)** is an autonomous, zero-server native desktop application engineered for corporate recurring debit billing, subscription contract lifecycle management, and bank clearing batch processing.

Unlike cloud-dependent SaaS solutions that introduce third-party compliance exposure for payment card industry data, **LoopIT** is 100% self-contained:
* **Zero External Cloud Locks:** The entire relational state machine, encryption runtime, and bank lot generators execute locally in an isolated Rust binary.
* **AES-256-GCM Vault:** Primary Account Numbers (PAN) and sensitive financial tokens are encrypted in-memory and at rest with hardware-accelerated AES-256-GCM.
* **HMAC-SHA256 Deduplication:** Blind cryptographic hashing prevents duplicate contract debits without exposing raw cardholder data.
* **Atomic Batch Export:** Direct generation of processor-compliant bank transmission files (*Archivos de Envío*) with transactional rollback guarantees.

```
[ CLIENT CONTRACT ] ──▶ [ ATOMIC DEBIT CYCLE ] ──▶ [ AES-256 VAULT ] ──▶ [ BATCH LOT (.TXT/.XLSX) ]
  (Installment Plan)      (Pendiente → Enviado)       (In-Memory Rust)         (Bank Clearance)
```

---

## 02 // TECHNICAL MATRIX

| Dimension | Specification |
|:---|:---|
| **Desktop Shell** | Tauri 2 (Lightweight native WebView2 runtime) |
| **Frontend Framework** | Angular 21 (Standalone Components, Reactive Signals, `@for`/`@if`) |
| **Backend Core** | Rust (rusqlite, aes_gcm, hmac, chrono, bcrypt, rust_xlsxwriter) |
| **Persistence** | Embedded SQLite with WAL mode (Zero database server required) |
| **IPC Pipeline** | Typed asynchronous `tauriInvoke<T>()` commands (No HTTP latency) |
| **Analytics Engine** | Interactive financial charts powered by Apache ECharts (`ngx-echarts`) |

---

## 03 // DATA MODEL & STATE LIFECYCLE

```
Client ──▶ Credit/Debit Cards ──▶ Associated Card Brand (Visa, Master, OCA)
   │
   ▼
Contract (Client + Selected Card + Products + Total Amount + Cuotas)
   │
   ▼
Debits (Auto-generated scheduled ledger: 1 per installment)
   │
   ▼ [State Machine]
PENDIENTE ──▶ ENVIADO ──▶ [ DEBITADO | RECHAZADO | ANULADO ]
```

---

## 04 // QUICK START & EXECUTION

### Prerequisites
* Node.js LTS (>= 18)
* Rust toolchain (`rustup update stable`)
* Visual Studio C++ Build Tools (Windows)

```bash
# 1. Install frontend dependencies
cd frontend
npm install
cd ..

# 2. Start desktop app in development mode
cargo tauri dev

# 3. Compile standalone production desktop binary
cargo tauri build
```

Production desktop installers are output to `src-tauri/target/release/bundle/`.

---

## 05 // REPOSITORY STRUCTURE

```text
LoopIT/
├── frontend/                    # Angular 21 Reactive Application
│   └── src/app/
│       ├── features/            # Isolated domain screens (Contratos, Débitos, Clientes)
│       ├── services/            # State stores leveraging Angular Signals
│       ├── models/              # TypeScript data interfaces
│       └── shared/              # Reusable UI widgets & ECharts wrappers
├── src-tauri/                   # Rust Native Core & IPC Handlers
│   ├── src/
│   │   ├── commands/            # Tauri invoke dispatchers
│   │   ├── crypto/              # AES-256-GCM & HMAC-SHA256 engines
│   │   ├── db/                  # SQLite schema migrations & queries
│   │   └── main.rs              # Desktop lifecycle orchestrator
│   └── Cargo.toml
├── CLAUDE.md                    # Technical reference specification
└── SETUP.md                     # Step-by-step developer onboarding
```

---

```text
© 2026 LBM STUDIOS // LUCAS BEATHYATE MASCHERINI. ALL RIGHTS RESERVED.
ENTERPRISE FINANCIAL SYSTEMS ARCHITECTURE.
```
