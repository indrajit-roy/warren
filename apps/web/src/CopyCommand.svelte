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
    gap: 8px;
    padding: 6px 6px 6px 16px;
    border-radius: 10px;
    background: var(--paper-2);
  }
  code {
    flex: 1;
    min-width: 0;
    overflow-x: auto;
    white-space: nowrap;
    font: 15px/1.5 var(--mono);
    color: var(--night);
    scrollbar-width: none;
    /* On a narrow screen the line is longer than the field. The fade shows that it goes on. */
    mask-image: linear-gradient(90deg, #000 calc(100% - 16px), transparent);
  }
  .prompt {
    margin-right: 10px;
    color: var(--ink-3);
    user-select: none;
  }
  button {
    flex: none;
    /* "Copied" is wider than "Copy". The fixed width keeps the field still. */
    width: 76px;
    padding: 10px 0;
    border: 0;
    border-radius: 7px;
    /* The one main action of the page. */
    background: var(--night);
    color: #eaf0ff;
    font: 600 14px/1 var(--sans);
    cursor: pointer;
    transition:
      background-color 0.15s,
      transform 0.12s;
  }
  button:hover {
    background: var(--twilight);
  }
  button:active {
    transform: scale(0.96);
  }
</style>
