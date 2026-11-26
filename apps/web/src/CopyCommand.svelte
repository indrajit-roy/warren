<script lang="ts">
  // A Terminal command with a button that copies it.
  let { command }: { command: string } = $props();
  let copied = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  /** Copies the command, and shows "Copied" for two seconds. */
  async function copy() {
    await navigator.clipboard.writeText(command);
    copied = true;
    clearTimeout(timer);
    timer = setTimeout(() => (copied = false), 2000);
  }
</script>

<div class="command">
  <code><span class="prompt" aria-hidden="true">$</span>{command}</code>
  <button type="button" onclick={copy} aria-live="polite">{copied ? "Copied" : "Copy"}</button>
</div>

<style>
  .command {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 10px 10px 16px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--deep);
  }
  code {
    flex: 1;
    min-width: 0;
    overflow-x: auto;
    white-space: nowrap;
    font: 14px/1.5 var(--mono);
    color: var(--ink);
    scrollbar-width: none;
  }
  .prompt {
    margin-right: 10px;
    color: var(--ink-3);
    user-select: none;
  }
  button {
    flex: none;
    min-width: 72px;
    padding: 8px 14px;
    border: 0;
    border-radius: 7px;
    background: var(--glow);
    color: var(--deep);
    font: 600 14px/1 var(--sans);
    cursor: pointer;
  }
  button:hover {
    background: var(--light);
  }
  button:focus-visible {
    outline: 2px solid var(--light);
    outline-offset: 2px;
  }
</style>
