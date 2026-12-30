# ForgeGate

Lightweight, open-source, BYOK multi-project prompt splitter & verifier built with Rust + Tauri v2.

**Status: Under Active Development**

## What ForgeGate Is

ForgeGate is a lightweight desktop application (Rust + Tauri v2 backend, Svelte/TypeScript/Tailwind frontend) that splits complex AI goals into atomic, non-overlapping prompt cards. It tracks multiple projects, detects their tech stack, and lets you manage AI model access via your own API keys — no vendor lock-in.

## Why It Exists

- **Avoid mega-prompts**: Large, all-in-one prompts are brittle and hard to verify. ForgeGate splits a goal into small, testable slices.
- **Multi-project tracking**: Register and scan local project folders; detect tech stack, last commit, uncommitted changes, and missing `STATE.md`.
- **Low RAM footprint**: A Tauri desktop app — no background daemons, no database engines, no heavy UI component libraries.
- **BYOK model freedom**: Bring your own keys. Supports Ollama (local, zero-cost) and any OpenAI-compatible endpoint. Never hardcodes API keys or vendor-only SDKs.

## Prerequisites

- **Rust** — `cargo` and `rustc` must be on `PATH`
- **Node.js** — LTS recommended (for the Vite/Svelte frontend)
- **Tauri v2 system dependencies** — on Windows, the WebView2 runtime is required

## Local Setup & Run

From the repository root:

```bash
# Install frontend dependencies
npm install --prefix client

# Build the frontend (Vite)
npm run build --prefix client

# Check the Rust backend compiles
cargo check --manifest-path src-tauri/Cargo.toml

# Run the Tauri app in dev mode
cargo tauri dev --manifest-path src-tauri/Cargo.toml
```

Or from within `client/`:

```bash
cd client
npm install
npm run build
cd ..
cargo tauri dev --manifest-path src-tauri/Cargo.toml
```

## BYOK Model Setup

ForgeGate never stores raw secrets. You provide the environment variable name, and the API key is read from your environment at runtime.

### Ollama (local, zero-cost)

1. Install [Ollama](https://ollama.com) and pull a model (e.g. `ollama pull llama2`)
2. In ForgeGate: Provider = `Ollama`, Base URL = `http://localhost:11434`, Model Name = `llama2`, API Key Env Var = leave blank

### OpenAI-Compatible

1. Set your API key in your shell environment (e.g. `export OPENAI_API_KEY=sk-...`)
2. In ForgeGate: Provider = `OpenAI-Compatible`, Base URL = `https://api.openai.com/v1`, Model Name = `gpt-4o`, API Key Env Var = `OPENAI_API_KEY`

## Current Features vs. Roadmap

### Built (P01–P05)

- **P01**: Project scaffold — git init, .gitignore, CLAUDE.md, README.md, MIT LICENSE, GitHub repo
- **P02**: Minimal Tauri v2 app shell — Rust backend (`src-tauri/src/lib.rs`) + Svelte/TypeScript/Tailwind frontend (`client/src/App.svelte`)
- **P03**: Core data structures + local JSON persistence — `models.rs` (ProjectEntry, PromptCard, PromptQueue, ModelConfig), `storage.rs` (load/save `registry.json` and `config.json` to OS app-data directory), Tauri commands (`load_registry`, `save_registry`, `load_model_config`, `save_model_config`)
- **P04**: Lightweight repository scanner — `scanner.rs` detects tech stack (Rust/Node/Python/Java/Go/Unknown) via manifest files, runs read-only `git status --short` and `git log -1 --oneline`, checks for `STATE.md`, computes gaps
- **P05**: BYOK HTTP client + Prompt Splitter engine + frontend integration — `llm.rs` (Ollama + OpenAI-compatible `complete()`), `splitter.rs` (Anti-Mega-Prompt system prompt, JSON fence-stripping, `generate_prompt_queue` Tauri command), Svelte frontend wiring (3-panel layout, project sidebar, workbench with Copy Prompt, model settings form)

### Roadmap (Planned, Not Yet Built)

- **P06**: Verifier Gate — run each PromptCard's `verify_command`, track Passed/Failed status, retry counting
- **P07**: Agent Runner — autonomous execution loop that feeds completed cards back into the queue

## Contributing

1. Fork the repo
2. Create a feature branch (`git checkout -b feat/your-feature`)
3. Verify before commit (`cargo check`, `cargo test`, or `npm run build`)
4. Commit with a conventional message (`feat: ...`, `fix: ...`, `docs: ...`)
5. Push to `origin main`

## License

MIT License. See `LICENSE` for details.
