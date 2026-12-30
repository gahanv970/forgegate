# ForgeGate — Working Rules

## Project
ForgeGate is a lightweight Rust + Tauri v2 + Svelte/TypeScript/Tailwind multi-project AI orchestrator.

## Rules
1. **Zero-lock-in BYOK** — never hardcode API keys or vendor-only SDKs. All model access goes through user-supplied keys and provider-agnostic clients.
2. **Verify before commit** — run the relevant check (`cargo check`, `cargo test`, or `npm run build`) before any commit.
3. **Git** — after every verified prompt: stage changes, make a clear conventional commit (`feat: ...`, `chore: ...`), then push to `origin main`.
4. **Scope** — only modify files requested in the active prompt; do not refactor unrelated code.
