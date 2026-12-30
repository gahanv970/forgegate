<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'

  const isTauri = typeof (window as any).__TAURI_INTERNALS__ !== 'undefined'

  type ModelProvider = 'Ollama' | 'OpenAICompatible' | 'Anthropic' | 'OpenAI'
  type ProjectStatus = 'Active' | 'Paused' | 'Completed'

  interface ProjectEntry {
    id: string
    name: string
    path: string
    status: ProjectStatus
    stack: string
    last_commit: string | null
    gaps: string[]
  }

  interface PromptCard {
    id: string
    title: string
    objective: string
    allowed_paths: string[]
    forbidden_paths: string[]
    acceptance_criteria: string[]
    verify_command: string | null
    status: string
    retry_count: number
  }

  interface ModelConfig {
    provider: ModelProvider
    base_url: string
    model_name: string
    api_key_env_var: string
  }

  let projects: ProjectEntry[] = []
  let promptCards: PromptCard[] = []
  let goalInput = ''
  let modelConfig: ModelConfig = {
    provider: 'Ollama',
    base_url: '',
    model_name: '',
    api_key_env_var: '',
  }
  let newProjectPath = ''
  let loading = false
  let statusMessage = ''
  let expandedCards = new Set<string>()

  function stackBadgeClass(stack: string): string {
    switch (stack) {
      case 'Rust':
        return 'bg-orange-500/20 text-orange-400 border border-orange-500/30'
      case 'Node':
        return 'bg-emerald-500/20 text-emerald-400 border border-emerald-500/30'
      case 'Python':
        return 'bg-yellow-500/20 text-yellow-400 border border-yellow-500/30'
      case 'Java':
        return 'bg-red-500/20 text-red-400 border border-red-500/30'
      case 'Go':
        return 'bg-blue-500/20 text-blue-400 border border-blue-500/30'
      default:
        return 'bg-slate-500/20 text-slate-400 border border-slate-500/30'
    }
  }

  function statusBadgeClass(status: string): string {
    switch (status) {
      case 'Active':
        return 'bg-emerald-500/15 text-emerald-400 border border-emerald-500/25'
      case 'Paused':
        return 'bg-amber-500/15 text-amber-400 border border-amber-500/25'
      case 'Completed':
        return 'bg-purple-500/15 text-purple-400 border border-purple-500/25'
      default:
        return 'bg-slate-500/15 text-slate-400 border border-slate-500/25'
    }
  }

  async function loadProjects() {
    if (!isTauri) return
    try {
      const reg = await invoke<ProjectEntry[]>('load_registry')
      projects = reg
    } catch (e) {
      statusMessage = `Failed to load projects: ${e}`
    }
  }

  async function scanAndSaveProject(path: string) {
    if (!isTauri) return
    try {
      loading = true
      statusMessage = 'Scanning project...'
      const entry = await invoke<ProjectEntry>('scan_project_folder', { path })
      await invoke<void>('save_registry', {
        registry: { projects: [...projects, entry] },
      })
      newProjectPath = ''
      await loadProjects()
      statusMessage = `Project "${entry.name}" scanned and saved`
    } catch (e) {
      statusMessage = `Scan failed: ${e}`
    } finally {
      loading = false
    }
  }

  async function deleteProject(id: string) {
    if (!isTauri) return
    try {
      await invoke<void>('save_registry', {
        registry: { projects: projects.filter((p) => p.id !== id) },
      })
      await loadProjects()
    } catch (e) {
      statusMessage = `Delete failed: ${e}`
    }
  }

  async function generateQueue() {
    if (!goalInput.trim()) {
      statusMessage = 'Please enter a goal'
      return
    }
    if (!isTauri) {
      statusMessage = 'Backend unavailable in browser preview'
      return
    }
    try {
      loading = true
      statusMessage = 'Generating prompt queue...'
      const cards = await invoke<PromptCard[]>('generate_prompt_queue', {
        project_id: 'manual',
        goal: goalInput,
        project_context: '',
      })
      promptCards = cards
      statusMessage = `Generated ${cards.length} prompt card(s)`
    } catch (e) {
      statusMessage = `Generation failed: ${e}`
    } finally {
      loading = false
    }
  }

  function formatCardAsMarkdown(card: PromptCard): string {
    const lines: string[] = []
    lines.push(`# ${card.title}`)
    lines.push('')
    lines.push('## Objective')
    lines.push('')
    lines.push(card.objective)
    lines.push('')
    lines.push('## Allowed Paths')
    lines.push('')
    lines.push(card.allowed_paths.length ? card.allowed_paths.join(', ') : '(none)')
    lines.push('')
    lines.push('## Forbidden Paths')
    lines.push('')
    lines.push(card.forbidden_paths.length ? card.forbidden_paths.join(', ') : '(none)')
    lines.push('')
    lines.push('## Acceptance Criteria')
    lines.push('')
    card.acceptance_criteria.forEach((c) => lines.push(`- [ ] ${c}`))
    lines.push('')
    lines.push('## Verify Command')
    lines.push('')
    lines.push('```')
    lines.push(card.verify_command ?? '(none)')
    lines.push('```')
    return lines.join('\n')
  }

  async function copyCardPrompt(card: PromptCard) {
    const md = formatCardAsMarkdown(card)
    try {
      await navigator.clipboard.writeText(md)
      statusMessage = `Copied "${card.title}" to clipboard`
    } catch (e) {
      statusMessage = `Copy failed: ${e}`
    }
  }

  async function loadModelConfig() {
    if (!isTauri) return
    try {
      const cfg = await invoke<ModelConfig>('load_model_config')
      modelConfig = cfg
    } catch (e) {
      statusMessage = `Failed to load model config: ${e}`
    }
  }

  async function saveModelConfig() {
    if (!isTauri) return
    try {
      await invoke<void>('save_model_config', { config: modelConfig })
      statusMessage = 'Model config saved'
    } catch (e) {
      statusMessage = `Save config failed: ${e}`
    }
  }

  function toggleCard(id: string) {
    const next = new Set(expandedCards)
    if (next.has(id)) {
      next.delete(id)
    } else {
      next.add(id)
    }
    expandedCards = next
  }

  onMount(async () => {
    await loadProjects()
    await loadModelConfig()
  })
</script>

<div class="flex flex-col h-screen bg-[#0d0f14] text-[#e4e6ec] font-sans overflow-hidden">
  <!-- Top Header Bar -->
  <header class="flex items-center justify-between px-5 py-3 border-b border-white/[0.07] bg-[#13161f] flex-shrink-0">
    <div class="flex items-center gap-3">
      <div class="flex items-center gap-2.5">
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
          <path d="M12 2L2 7l10 5 10-5-10-5z" fill="#14b8a6" />
          <path d="M2 17l10 5 10-5M2 12l10 5 10-5" stroke="#14b8a6" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
        <h1 class="text-base font-semibold tracking-tight text-white">ForgeGate</h1>
      </div>
      <span class="text-[11px] text-[#7d8590] font-mono">v0.1.0</span>
    </div>

    <div class="flex items-center gap-3">
      {#if !isTauri}
        <div class="flex items-center gap-2 text-xs text-[#7d8590] bg-[#f59e0b]/10 border border-[#f59e0b]/20 rounded-md px-3 py-1.5">
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="#f59e0b" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <circle cx="12" cy="12" r="10" />
            <line x1="12" y1="8" x2="12" y2="12" />
            <line x1="12" y1="16" x2="12.01" y2="16" />
          </svg>
          <span>Running in browser preview — launch via <code class="font-mono text-[#f59e0b]">tauri dev</code> for native backend</span>
        </div>
      {:else}
        <div class="flex items-center gap-1.5 text-xs text-[#14b8a6] bg-[#14b8a6]/10 border border-[#14b8a6]/20 rounded-md px-3 py-1.5">
          <span class="w-1.5 h-1.5 rounded-full bg-[#14b8a6] animate-pulse"></span>
          <span>Desktop Connected</span>
        </div>
      {/if}

      {#if statusMessage}
        <div class="text-xs text-[#f59e0b] bg-[#f59e0b]/10 border border-[#f59e0b]/20 rounded-md px-3 py-1.5 max-w-[400px] truncate">
          {statusMessage}
        </div>
      {/if}
    </div>
  </header>

  <!-- 3-Panel Grid -->
  <div class="grid grid-cols-[260px_1fr_300px] h-[calc(100vh-52px)] overflow-hidden">
    <!-- Left Sidebar: Projects -->
    <aside class="flex flex-col border-r border-white/[0.07] bg-[#13161f] overflow-hidden min-w-0">
      <div class="px-4 py-3 border-b border-white/[0.07] flex-shrink-0">
        <h2 class="text-xs font-medium text-[#7d8590] uppercase tracking-wider">Projects</h2>
      </div>

      <div class="flex-1 overflow-y-auto px-3 py-3 space-y-2 min-w-0">
        {#if projects.length === 0}
          <div class="flex flex-col items-center justify-center py-8 text-center">
            <div class="text-[#4a5260] text-sm mb-1">No projects yet</div>
            <div class="text-[#4a5260] text-xs">Add a folder path below</div>
          </div>
        {:else}
          {#each projects as project}
            <div class="group rounded-md border border-white/[0.07] bg-[#0d0f14] p-3 hover:border-white/[0.12] transition-colors">
              <div class="flex items-start justify-between gap-2 mb-1.5">
                <span class="text-sm font-medium text-[#e4e6ec] truncate min-w-0">{project.name}</span>
                <span class="text-[10px] font-medium uppercase tracking-wider px-1.5 py-0.5 rounded {statusBadgeClass(project.status)} flex-shrink-0">
                  {project.status}
                </span>
              </div>
              <div class="text-[11px] font-mono text-[#4a5260] truncate mb-2">{project.path}</div>
              <div class="flex items-center gap-2 mb-2">
                <span class="text-[10px] font-medium uppercase tracking-wider px-1.5 py-0.5 rounded {stackBadgeClass(project.stack)}">
                  {project.stack}
                </span>
                {#if project.last_commit}
                  <span class="text-[10px] font-mono text-[#4a5260] truncate">{project.last_commit}</span>
                {/if}
              </div>
              {#if project.gaps.length > 0}
                <div class="flex gap-1 flex-wrap mb-2">
                  {#each project.gaps as gap}
                    <span class="text-[10px] bg-red-500/10 border border-red-500/20 text-red-400 px-1.5 py-0.5 rounded">
                      {gap}
                    </span>
                  {/each}
                </div>
              {/if}
              <button
                onclick={() => deleteProject(project.id)}
                class="text-[10px] text-red-400/70 hover:text-red-400 transition-colors"
              >
                Remove
              </button>
            </div>
          {/each}
        {/if}
      </div>

      <!-- Add Project (below list) -->
      <div class="flex-shrink-0 border-t border-white/[0.07] p-3 space-y-2">
        <input
          type="text"
          placeholder="Project folder path..."
          bind:value={newProjectPath}
          class="w-full bg-[#0d0f14] border border-white/[0.07] rounded-md px-3 py-2 text-xs text-[#e4e6ec] placeholder-[#4a5260] focus:outline-none focus:border-[#14b8a6]/50 font-mono"
        />
        <button
          onclick={() => scanAndSaveProject(newProjectPath)}
          disabled={loading || !newProjectPath.trim()}
          class="w-full bg-[#14b8a6] hover:bg-[#0d9488] disabled:opacity-40 disabled:cursor-not-allowed text-[#0d0f14] text-xs font-medium px-3 py-2 rounded-md transition-colors"
        >
          {loading ? 'Scanning...' : 'Add Project'}
        </button>
      </div>
    </aside>

    <!-- Center: Orchestration Workbench -->
    <main class="flex flex-col bg-[#0d0f14] overflow-hidden min-w-0">
      <div class="px-5 py-3 border-b border-white/[0.07] flex-shrink-0">
        <h1 class="text-sm font-semibold text-[#e4e6ec]">Orchestration Workbench</h1>
      </div>

      <div class="flex-1 overflow-y-auto px-5 py-4 space-y-4">
        <div class="flex gap-2">
          <input
            type="text"
            placeholder="Enter orchestration goal..."
            bind:value={goalInput}
            class="flex-1 bg-[#13161f] border border-white/[0.07] rounded-md px-3 py-2 text-sm text-[#e4e6ec] placeholder-[#4a5260] focus:outline-none focus:border-[#14b8a6]/50"
          />
          <button
            onclick={generateQueue}
            disabled={loading || !goalInput.trim()}
            class="bg-[#14b8a6] hover:bg-[#0d9488] disabled:opacity-40 disabled:cursor-not-allowed text-[#0d0f14] text-sm font-medium px-4 py-2 rounded-md transition-colors whitespace-nowrap"
          >
            {loading ? 'Generating...' : 'Split into Prompt Queue'}
          </button>
        </div>

        <div class="space-y-2">
          <div class="flex items-center justify-between">
            <h3 class="text-xs font-medium text-[#7d8590] uppercase tracking-wider">Prompt Queue</h3>
            <span class="text-[11px] font-mono text-[#4a5260]">{promptCards.length}</span>
          </div>

          {#if promptCards.length === 0}
            <div class="flex flex-col items-center justify-center py-12 text-center">
              <div class="text-[#4a5260] text-sm mb-1">No prompt cards yet</div>
              <div class="text-[#4a5260] text-xs">Enter a goal above and split</div>
            </div>
          {:else}
            <div class="space-y-2">
              {#each promptCards as card}
                <div class="rounded-md border border-white/[0.07] bg-[#13161f] overflow-hidden">
                  <button
                    onclick={() => toggleCard(card.id)}
                    class="w-full flex items-center justify-between px-4 py-3 text-left hover:bg-white/[0.02] transition-colors"
                  >
                    <div class="flex items-center gap-3 min-w-0">
                      <svg
                        class="w-3 h-3 text-[#4a5260] transition-transform flex-shrink-0"
                        class:rotate-90={expandedCards.has(card.id)}
                        fill="none"
                        viewBox="0 0 24 24"
                        stroke="currentColor"
                        stroke-width="2"
                      >
                        <path stroke-linecap="round" stroke-linejoin="round" d="M9 5l7 7-7 7" />
                      </svg>
                      <span class="text-sm font-medium text-[#e4e6ec] truncate">{card.title}</span>
                    </div>
                    <span class="text-[10px] font-medium uppercase tracking-wider px-1.5 py-0.5 rounded bg-white/[0.05] text-[#7d8590] flex-shrink-0">
                      {card.status}
                    </span>
                  </button>

                  {#if expandedCards.has(card.id)}
                    <div class="px-4 py-3 border-t border-white/[0.07] space-y-3">
                      <div>
                        <div class="text-[10px] font-medium uppercase tracking-wider text-[#7d8590] mb-1">Objective</div>
                        <p class="text-sm text-[#e4e6ec] leading-relaxed">{card.objective}</p>
                      </div>
                      <div>
                        <div class="text-[10px] font-medium uppercase tracking-wider text-[#7d8590] mb-1">Allowed Paths</div>
                        <div class="flex gap-1.5 flex-wrap">
                          {#each card.allowed_paths as path}
                            <span class="text-[11px] font-mono bg-[#0d0f14] border border-white/[0.07] text-[#14b8a6] px-2 py-0.5 rounded">
                              {path}
                            </span>
                          {/each}
                        </div>
                      </div>
                      {#if card.forbidden_paths.length > 0}
                        <div>
                          <div class="text-[10px] font-medium uppercase tracking-wider text-[#7d8590] mb-1">Forbidden Paths</div>
                          <div class="flex gap-1.5 flex-wrap">
                            {#each card.forbidden_paths as path}
                              <span class="text-[11px] font-mono bg-[#0d0f14] border border-red-500/20 text-red-400 px-2 py-0.5 rounded">
                                {path}
                              </span>
                            {/each}
                          </div>
                        </div>
                      {/if}
                      <div>
                        <div class="text-[10px] font-medium uppercase tracking-wider text-[#7d8590] mb-1">Acceptance Criteria</div>
                        <ul class="space-y-1">
                          {#each card.acceptance_criteria as criterion}
                            <li class="text-sm text-[#e4e6ec] flex gap-2">
                              <span class="text-[#14b8a6] mt-0.5">•</span>
                              <span>{criterion}</span>
                            </li>
                          {/each}
                        </ul>
                      </div>
                      <div>
                        <div class="text-[10px] font-medium uppercase tracking-wider text-[#7d8590] mb-1">Verify Command</div>
                        <div class="bg-[#0d0f14] border border-white/[0.07] rounded px-3 py-2 text-[12px] font-mono text-[#e4e6ec] overflow-x-auto">
                          {card.verify_command ?? '(none)'}
                        </div>
                      </div>
                      <div>
                        <button
                          onclick={() => copyCardPrompt(card)}
                          class="text-xs text-[#14b8a6] hover:text-[#0d9488] border border-[#14b8a6]/30 hover:border-[#14b8a6]/50 px-3 py-1.5 rounded-md transition-colors"
                        >
                          Copy Prompt
                        </button>
                      </div>
                    </div>
                  {/if}
                </div>
              {/each}
            </div>
          {/if}
        </div>
      </div>
    </main>

    <!-- Right Panel: Model Settings -->
    <aside class="flex flex-col border-l border-white/[0.07] bg-[#13161f] overflow-hidden min-w-0">
      <div class="px-4 py-3 border-b border-white/[0.07] flex-shrink-0">
        <h2 class="text-xs font-medium text-[#7d8590] uppercase tracking-wider">Model Settings</h2>
      </div>

      <div class="flex-1 overflow-y-auto px-4 py-4 space-y-4">
        <div class="space-y-1.5">
          <label for="provider-select" class="text-[11px] font-medium text-[#7d8590] uppercase tracking-wider">Provider</label>
          <select
            id="provider-select"
            bind:value={modelConfig.provider}
            class="w-full bg-[#0d0f14] border border-white/[0.07] rounded-md px-3 py-2 text-sm text-[#e4e6ec] focus:outline-none focus:border-[#14b8a6]/50"
          >
            <option value="Ollama">Ollama (Local)</option>
            <option value="OpenAICompatible">OpenAI-Compatible</option>
          </select>
        </div>

        <div class="space-y-1.5">
          <label for="base-url" class="text-[11px] font-medium text-[#7d8590] uppercase tracking-wider">Base URL</label>
          <input
            id="base-url"
            type="text"
            placeholder="http://localhost:11434"
            bind:value={modelConfig.base_url}
            class="w-full bg-[#0d0f14] border border-white/[0.07] rounded-md px-3 py-2 text-sm text-[#e4e6ec] placeholder-[#4a5260] focus:outline-none focus:border-[#14b8a6]/50 font-mono"
          />
        </div>

        <div class="space-y-1.5">
          <label for="model-name" class="text-[11px] font-medium text-[#7d8590] uppercase tracking-wider">Model Name</label>
          <input
            id="model-name"
            type="text"
            placeholder="e.g. llama2, gpt-4o"
            bind:value={modelConfig.model_name}
            class="w-full bg-[#0d0f14] border border-white/[0.07] rounded-md px-3 py-2 text-sm text-[#e4e6ec] placeholder-[#4a5260] focus:outline-none focus:border-[#14b8a6]/50 font-mono"
          />
        </div>

        <div class="space-y-1.5">
          <label for="api-key-env-var" class="text-[11px] font-medium text-[#7d8590] uppercase tracking-wider">API Key Env Var</label>
          <input
            id="api-key-env-var"
            type="text"
            placeholder="e.g. OPENAI_API_KEY"
            bind:value={modelConfig.api_key_env_var}
            class="w-full bg-[#0d0f14] border border-white/[0.07] rounded-md px-3 py-2 text-sm text-[#e4e6ec] placeholder-[#4a5260] focus:outline-none focus:border-[#14b8a6]/50 font-mono"
            title="Never store raw secrets. Only the environment variable name is stored."
          />
          <p class="text-[10px] text-[#4a5260] leading-relaxed">
            Keys are read from environment at runtime — never stored in git-tracked files.
          </p>
        </div>

        <div class="flex gap-2 pt-2">
          <button
            onclick={loadModelConfig}
            disabled={loading}
            class="flex-1 bg-white/[0.05] hover:bg-white/[0.08] disabled:opacity-40 text-[#e4e6ec] text-xs font-medium px-3 py-2 rounded-md border border-white/[0.07] transition-colors"
          >
            Load
          </button>
          <button
            onclick={saveModelConfig}
            disabled={loading}
            class="flex-1 bg-[#14b8a6] hover:bg-[#0d9488] disabled:opacity-40 text-[#0d0f14] text-xs font-medium px-3 py-2 rounded-md transition-colors"
          >
            Save
          </button>
        </div>

        {#if modelConfig.provider === 'Ollama'}
          <div class="rounded-md border border-[#14b8a6]/20 bg-[#14b8a6]/5 p-3">
            <div class="text-[10px] font-medium text-[#14b8a6] uppercase tracking-wider mb-1">Ollama (Local, Zero-Cost)</div>
            <p class="text-[11px] text-[#7d8590] leading-relaxed">
              Run <code class="font-mono text-[#14b8a6]">ollama serve</code> locally. No API key needed.
            </p>
          </div>
        {:else}
          <div class="rounded-md border border-[#f59e0b]/20 bg-[#f59e0b]/5 p-3">
            <div class="text-[10px] font-medium text-[#f59e0b] uppercase tracking-wider mb-1">OpenAI-Compatible</div>
            <p class="text-[11px] text-[#7d8590] leading-relaxed">
              Set <code class="font-mono text-[#f59e0b]">OPENAI_API_KEY</code> in your shell environment.
            </p>
          </div>
        {/if}
      </div>
    </aside>
  </div>
</div>