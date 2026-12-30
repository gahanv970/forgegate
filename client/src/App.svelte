<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'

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

  function stackBadgeClass(stack: string): string {
    switch (stack) {
      case 'Rust':
        return 'bg-orange-500 text-orange-900'
      case 'Node':
        return 'bg-green-500 text-green-900'
      case 'Python':
        return 'bg-yellow-500 text-yellow-900'
      case 'Java':
        return 'bg-red-500 text-red-900'
      case 'Go':
        return 'bg-blue-500 text-blue-900'
      default:
        return 'bg-slate-600 text-slate-300'
    }
  }

  function statusBadgeClass(status: string): string {
    switch (status) {
      case 'Active':
        return 'bg-green-500 text-green-900'
      case 'Paused':
        return 'bg-amber-500 text-amber-900'
      case 'Completed':
        return 'bg-purple-500 text-purple-900'
      default:
        return 'bg-slate-600 text-slate-300'
    }
  }

  async function loadProjects() {
    try {
      const reg = await invoke<ProjectEntry[]>('load_registry')
      projects = reg
    } catch (e) {
      statusMessage = `Failed to load projects: ${e}`
    }
  }

  async function scanAndSaveProject(path: string) {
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
    try {
      const cfg = await invoke<ModelConfig>('load_model_config')
      modelConfig = cfg
    } catch (e) {
      statusMessage = `Failed to load model config: ${e}`
    }
  }

  async function saveModelConfig() {
    try {
      await invoke<void>('save_model_config', { config: modelConfig })
      statusMessage = 'Model config saved'
    } catch (e) {
      statusMessage = `Save config failed: ${e}`
    }
  }

  onMount(async () => {
    await loadProjects()
    await loadModelConfig()
  })
</script>

<div class="app-shell">
  <!-- Left Sidebar: Projects -->
  <aside class="sidebar-left">
    <div class="sidebar-header">
      <h2 class="text-lg font-bold">Projects</h2>
    </div>
    <div class="sidebar-content space-y-3">
      <div class="flex gap-2">
        <input
          id="new-project-path"
          type="text"
          placeholder="Project folder path..."
          bind:value={newProjectPath}
          class="flex-1 bg-slate-800 border border-slate-600 rounded px-3 py-2 text-sm focus:outline-none focus:border-purple-500"
        />
        <button
          onclick={() => scanAndSaveProject(newProjectPath)}
          disabled={loading || !newProjectPath.trim()}
          class="bg-purple-600 hover:bg-purple-500 disabled:opacity-50 disabled:cursor-not-allowed text-white px-3 py-2 text-sm rounded transition-colors"
        >
          {loading ? 'Scanning...' : 'Add Project'}
        </button>
      </div>

      {#if statusMessage}
        <div class="text-xs text-amber-400 bg-amber-900/20 border border-amber-700/30 rounded px-3 py-2 mb-3">
          {statusMessage}
        </div>
      {/if}

      {#if projects.length === 0}
        <p class="text-xs text-slate-500 text-center py-4">No projects yet. Add a project folder path above.</p>
      {:else}
        <ul class="space-y-2">
          {#each projects as project}
            <li class="project-item p-3 bg-slate-800 border border-slate-700 rounded">
              <div class="flex justify-between items-start mb-1">
                <span class="font-semibold text-slate-200">{project.name}</span>
                <span class="text-xs px-2 py-0.5 rounded-full uppercase tracking-tighter {statusBadgeClass(project.status)}">
                  {project.status}
                </span>
              </div>
              <div class="text-xs text-slate-400 mb-1">{project.path}</div>
              <div class="flex gap-2 mb-2">
                <span class="text-xs px-2 py-0.5 rounded uppercase tracking-tighter {stackBadgeClass(project.stack)}">
                  {project.stack}
                </span>
                {#if project.last_commit}
                  <span class="text-xs text-slate-500 italic">{project.last_commit}</span>
                {/if}
              </div>
              {#if project.gaps.length > 0}
                <div class="flex gap-1 flex-wrap">
                  {#each project.gaps as gap}
                    <span class="text-xs bg-red-900/30 border border-red-800 text-red-400 px-2 py-0.5 rounded">
                      {gap}
                    </span>
                  {/each}
                </div>
              {/if}
              <button
                onclick={() => deleteProject(project.id)}
                class="text-xs text-red-400 hover:text-red-300 underline decoration-red-900/50"
              >
                Remove
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  </aside>

  <!-- Center Pane: Orchestration Workbench -->
  <main class="workbench-center">
    <div class="pane-header">
      <h1 class="text-lg font-bold">Orchestration Workbench</h1>
    </div>
    <div class="pane-content space-y-4">
      <div class="goal-input">
        <label for="goal-input" class="block text-xs text-slate-400 mb-1">Goal</label>
        <input
          id="goal-input"
          type="text"
          placeholder="Enter orchestration goal..."
          bind:value={goalInput}
          class="w-full bg-slate-800 border border-slate-600 rounded px-3 py-2 text-sm focus:outline-none focus:border-purple-500"
        />
      </div>
      <div class="flex gap-2">
        <button
          onclick={generateQueue}
          disabled={loading || !goalInput.trim()}
          class="bg-purple-600 hover:bg-purple-500 disabled:opacity-50 disabled:cursor-not-allowed text-white px-4 py-2 text-sm rounded transition-colors font-medium"
        >
          {loading ? 'Generating...' : 'Split into Prompt Queue'}
        </button>
      </div>

      <div class="prompt-queue">
        <h3 class="text-xs text-slate-400 mb-3">Prompt Queue ({promptCards.length})</h3>
        {#if promptCards.length === 0}
          <p class="text-xs text-slate-500 text-center py-4">Queue will appear here after splitting a goal.</p>
        {:else}
          <div class="space-y-3">
            {#each promptCards as card}
              <details class="card bg-slate-800 border border-slate-700 rounded overflow-hidden">
                <summary class="flex justify-between items-center p-3 bg-slate-800/50 border-b border-slate-700 cursor-pointer hover:bg-slate-700">
                  <span class="font-semibold text-slate-200">{card.title}</span>
                  <span class="text-xs bg-slate-700 text-slate-300 px-2 py-0.5 rounded">
                    {card.status}
                  </span>
                </summary>
                <div class="p-4 space-y-3">
                  <div>
                    <span class="text-xs text-slate-400 uppercase tracking-wider block mb-1">Objective</span>
                    <p class="text-sm text-slate-200">{card.objective}</p>
                  </div>
                  <div>
                    <span class="text-xs text-slate-400 uppercase tracking-wider block mb-1">Allowed Paths</span>
                    <div class="flex gap-2 flex-wrap text-sm text-slate-300">
                      {#each card.allowed_paths as path}
                        <span class="bg-slate-700 px-2 py-1 rounded text-xs border border-slate-600">{path}</span>
                      {/each}
                    </div>
                  </div>
                  <div>
                    <span class="text-xs text-slate-400 uppercase tracking-wider block mb-1">Acceptance Criteria</span>
                    <ul class="list-disc list-inside text-sm text-slate-300 space-y-1">
                      {#each card.acceptance_criteria as criterion}
                        <li>{criterion}</li>
                      {/each}
                    </ul>
                  </div>
                  <div>
                    <span class="text-xs text-slate-400 uppercase tracking-wider block mb-1">Verify Command</span>
                    <div class="bg-slate-900 border border-slate-700 rounded px-3 py-2 text-sm font-mono text-slate-300 overflow-x-auto">
                      {card.verify_command ?? '(none)'}
                    </div>
                  </div>
                  <div>
                    <button
                      onclick={() => copyCardPrompt(card)}
                      class="bg-slate-600 hover:bg-slate-500 text-white px-3 py-1 text-xs rounded transition-colors"
                    >
                      Copy Prompt
                    </button>
                  </div>
                </div>
              </details>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  </main>

  <!-- Right Panel: Verifier & Model Settings -->
  <aside class="sidebar-right">
    <div class="sidebar-header">
      <h2 class="text-lg font-bold">Verifier & Model Settings</h2>
    </div>
    <div class="sidebar-content space-y-4">
      <div class="space-y-2">
        <label for="provider-select" class="text-xs text-slate-400 block mb-1">Provider</label>
        <select
          id="provider-select"
          bind:value={modelConfig.provider}
          class="w-full bg-slate-800 border border-slate-600 rounded px-3 py-2 text-sm focus:outline-none focus:border-purple-500"
        >
          <option value="Ollama">Ollama (BYOK)</option>
          <option value="OpenAICompatible">OpenAI-Compatible</option>
        </select>
      </div>
      <div class="space-y-2">
        <label for="base-url" class="text-xs text-slate-400 block mb-1">Base URL</label>
        <input
          id="base-url"
          type="text"
          placeholder="http://localhost:11434"
          bind:value={modelConfig.base_url}
          class="w-full bg-slate-800 border border-slate-600 rounded px-3 py-2 text-sm focus:outline-none focus:border-purple-500"
        />
      </div>
      <div class="space-y-2">
        <label for="model-name" class="text-xs text-slate-400 block mb-1">Model Name</label>
        <input
          id="model-name"
          type="text"
          placeholder="e.g. llama2, gpt-4o"
          bind:value={modelConfig.model_name}
          class="w-full bg-slate-800 border border-slate-600 rounded px-3 py-2 text-sm focus:outline-none focus:border-purple-500"
        />
      </div>
      <div class="space-y-2">
        <label for="api-key-env-var" class="text-xs text-slate-400 block mb-1">API Key Env Var</label>
        <input
          id="api-key-env-var"
          type="text"
          placeholder="e.g. OPENAI_API_KEY"
          bind:value={modelConfig.api_key_env_var}
          class="w-full bg-slate-800 border border-slate-600 rounded px-3 py-2 text-sm focus:outline-none focus:border-purple-500"
          title="Never store raw secrets. Only the environment variable name is stored."
        />
      </div>

      <div class="flex gap-2 mt-4">
        <button
          onclick={loadModelConfig}
          disabled={loading}
          class="flex-1 bg-slate-600 hover:bg-slate-500 disabled:opacity-50 text-white px-3 py-2 text-sm rounded transition-colors"
        >
          Load Config
        </button>
        <button
          onclick={saveModelConfig}
          disabled={loading}
          class="flex-1 bg-purple-600 hover:bg-purple-500 disabled:opacity-50 text-white px-3 py-2 text-sm rounded transition-colors font-medium"
        >
          Save Config
        </button>
      </div>

      <p class="text-xs text-slate-500 italic">
        API keys are read from your environment at runtime — never stored in git-tracked files.
      </p>
    </div>
  </aside>
</div>

<style>
  :global(.app-shell) {
    display: grid;
    grid-template-columns: 220px 1fr 240px;
    gap: 0.75rem;
    height: 100vh;
    font-family: system-ui, -apple-system, sans-serif;
    color: #e2e8f0;
    background-color: #0f172a;
  }

  :global(.sidebar-left),
  :global(.sidebar-right) {
    background-color: #1e293b;
    border-right: 1px solid #334155;
    border-left: 1px solid #334155;
    display: flex;
    flex-direction: column;
    overflow-y: auto;
  }

  :global(.sidebar-header) {
    padding: 0.75rem 1rem;
    border-bottom: 1px solid #334155;
    font-size: 0.875rem;
    font-weight: 600;
    color: #94a3b8;
  }

  :global(.sidebar-content) {
    flex: 1;
    padding: 1rem;
    overflow-y: auto;
  }

  :global(.workbench-center) {
    background-color: #1e293b;
    border-left: 1px solid #334155;
    border-right: 1px solid #334155;
    display: flex;
    flex-direction: column;
    overflow-y: auto;
  }

  :global(.pane-header) {
    padding: 0.75rem 1rem;
    border-bottom: 1px solid #334155;
    font-size: 1.125rem;
    font-weight: 600;
    color: #f1f5f9;
  }

  :global(.pane-content) {
    flex: 1;
    padding: 1rem;
    overflow-y: auto;
  }

  :global(.project-item) {
    padding: 0.75rem;
    border-bottom: 1px solid #334155;
    color: #94a3b8;
    font-size: 0.875rem;
  }
</style>