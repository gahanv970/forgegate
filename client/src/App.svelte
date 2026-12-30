<script>
  import svelteLogo from './assets/svelte.svg'
  import viteLogo from './assets/vite.svg'
  import heroImg from './assets/hero.png'
</script>

<div class="app-shell">
  <!-- Left Sidebar: Projects -->
  <aside class="sidebar-left">
    <div class="sidebar-header">
      <h2>Projects</h2>
    </div>
    <div class="sidebar-content">
      <ul>
        <li class="project-item">Project Alpha</li>
        <li class="project-item">Project Beta</li>
        <li class="project-item">Project Gamma</li>
      </ul>
    </div>
  </aside>

  <!-- Center Pane: Orchestration Workbench -->
  <main class="workbench-center">
    <div class="pane-header">
      <h1>Orchestration Workbench</h1>
    </div>
    <div class="pane-content">
      <div class="goal-input">
        <label for="goal-input">Goal</label>
        <input type="text" id="goal-input" placeholder="Enter orchestration goal..." />
      </div>
      <div class="prompt-queue">
        <h3>Prompt Queue</h3>
        <div class="queue-list">Queue will appear here</div>
      </div>
    </div>
  </main>

  <!-- Right Panel: Verifier & Model Settings -->
  <aside class="sidebar-right">
    <div class="sidebar-header">
      <h2>Verifier & Model Settings</h2>
    </div>
    <div class="sidebar-content">
      <div class="provider-selector">
        <label for="provider-select">Provider</label>
        <select id="provider-select">
          <option value="anthropic">Anthropic (BYOK)</option>
          <option value="openai">OpenAI</option>
          <option value="google">Google</option>
        </select>
      </div>
      <div class="model-settings">
        <label for="model-select">Model</label>
        <select id="model-select">
          <option value="claude-3-opus">Claude 3 Opus</option>
          <option value="claude-3-sonnet">Claude 3 Sonnet</option>
          <option value="gpt-4o">GPT-4o</option>
        </select>
      </div>
    </div>
  </aside>
</div>

<style>
  :global(.app-shell) {
    display: grid;
    grid-template-columns: 200px 1fr 200px;
    gap: 1rem;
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
  }

  :global(.pane-header) {
    padding: 0.75rem 1rem;
    border-bottom: 1px solid #334155;
    font-size: 1.25rem;
    font-weight: 600;
    color: #f1f5f9;
  }

  :global(.pane-content) {
    flex: 1;
    padding: 1rem;
    overflow-y: auto;
  }

  :global(.goal-input) {
    margin-bottom: 1rem;
  }

  :global(.goal-input label) {
    display: block;
    margin-bottom: 0.5rem;
    font-size: 0.875rem;
    color: #94a3b8;
  }

  :global(.goal-input input) {
    width: 100%;
    padding: 0.5rem;
    background-color: #334155;
    border: 1px solid #475569;
    border-radius: 4px;
    color: #f1f5f9;
    font-size: 1rem;
  }

  :global(.prompt-queue h3) {
    margin-bottom: 0.5rem;
    font-size: 0.875rem;
    color: #94a3b8;
  }

  :global(.prompt-queue .queue-list) {
    background-color: #334155;
    border: 1px solid #475569;
    border-radius: 4px;
    padding: 0.5rem;
    min-height: 100px;
  }

  :global(.project-item) {
    padding: 0.5rem 0;
    border-bottom: 1px solid #334155;
    color: #64748b;
    font-size: 0.875rem;
  }

  :global(.project-item:last-child) {
    border-bottom: none;
  }

  :global(.provider-selector),
  :global(.model-settings) {
    margin-bottom: 1rem;
  }

  :global(.provider-selector label),
  :global(.model-settings label) {
    display: block;
    margin-bottom: 0.5rem;
    font-size: 0.875rem;
    color: #94a3b8;
  }

  :global(.provider-selector select),
  :global(.model-settings select) {
    width: 100%;
    padding: 0.5rem;
    background-color: #334155;
    border: 1px solid #475569;
    border-radius: 4px;
    color: #f1f5f9;
    font-size: 0.875rem;
  }
</style>