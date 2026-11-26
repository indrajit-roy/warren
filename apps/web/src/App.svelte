<script lang="ts">
  // The download page: the install command for the person's system, the direct download,
  // the first steps in the app, and the open-source notices.
  import { onMount } from "svelte";
  import CopyCommand from "./CopyCommand.svelte";
  import { downloadUrl, formatSize, loadLatest, type Latest } from "./release";
  import { detectSystem, type System } from "./system";

  const systems: { id: System; label: string; needs: string; bar: string; terminal: string }[] = [
    {
      id: "mac",
      label: "macOS",
      needs: "A Mac with Apple silicon (M1 or newer).",
      bar: "menu bar",
      terminal: "Terminal",
    },
    {
      id: "linux",
      label: "Linux",
      needs: "Ubuntu 26.04 or newer, on an Intel or AMD processor (amd64).",
      bar: "top bar",
      terminal: "a terminal",
    },
  ];

  let system = $state<System>(detectSystem());
  let latest = $state<Latest | null>(null);
  let loadFailed = $state(false);

  const current = $derived(systems.find((item) => item.id === system) ?? systems[0]);
  const item = $derived(latest ? latest[system] : undefined);
  const command = `curl -fsSL ${location.origin} | sh`;

  onMount(async () => {
    try {
      latest = await loadLatest();
    } catch {
      loadFailed = true;
    }
  });
</script>

<main>
  <header>
    <img class="logo" src="/logo-white.svg" alt="Warren" width="147" height="32" />
  </header>

  <section class="hero">
    <h1>Your company VPN, in the {current.bar}.</h1>
    <p class="lead">
      Warren connects your Pritunl VPN profiles with one click. Only company domains go through the
      VPN. All other traffic uses your normal connection.
    </p>
  </section>

  <section class="card" aria-labelledby="install-title">
    <div class="tabs" role="tablist" aria-label="System">
      {#each systems as option (option.id)}
        <button
          type="button"
          role="tab"
          aria-selected={system === option.id}
          class:active={system === option.id}
          onclick={() => (system = option.id)}>{option.label}</button
        >
      {/each}
    </div>

    <h2 id="install-title">Install on {current.label}</h2>
    <p class="needs">{current.needs}</p>
    <p class="step-label">Open {current.terminal} and paste this line:</p>
    <CopyCommand {command} />
    <p class="hint">
      It takes about a minute. To update Warren later, paste the same line again.
      {#if system === "linux"}<code>sudo</code> asks for your password.{/if}
    </p>

    <div class="download">
      {#if item}
        <a href={downloadUrl(item)} download>Download {item.file}</a>
        <span>· version {item.version} · {formatSize(item.size)}</span>
      {:else if loadFailed}
        <span>The download list did not load. The command above still works.</span>
      {:else if latest}
        <span>No package for {current.label} yet.</span>
      {:else}
        <span>Loading the download…</span>
      {/if}
    </div>
  </section>

  <section aria-labelledby="next-title">
    <h2 id="next-title">After you install</h2>
    <ol class="steps">
      <li>
        <strong>Find the rabbit.</strong> Warren has no window in the Dock. Its icon, a rabbit in a
        circle, is in the {current.bar}.
      </li>
      <li>
        <strong>Add your profile.</strong> In Pritunl, make the profile link (URI) for your user.
        Paste it into Warren.
      </li>
      <li>
        <strong>Connect.</strong> The first time, {current.label} asks for your password. This installs
        the small helper that starts the VPN. It is normal.
      </li>
    </ol>
  </section>

  <section class="faq" aria-label="Questions">
    {#if system === "mac"}
      <details>
        <summary>Why a Terminal command, and not a normal download?</summary>
        <p>
          Warren is not signed by Apple yet. macOS marks each file that a browser or Slack downloads,
          and it does not open an unsigned app with that mark. The command downloads with
          <code>curl</code>, which does not add the mark. When the app is signed, a normal download
          will work.
        </p>
      </details>
      <details>
        <summary>Install from the zip by hand</summary>
        <p>
          Download the zip with Chrome or the Slack app (Safari unzips it by itself). Then paste this
          in Terminal:
        </p>
        <pre><code
            >T=$(mktemp -d) && ditto -xk ~/Downloads/{item?.file ?? "Warren-VERSION-mac-arm64.zip"} "$T" && rm -rf /Applications/Warren.app && mv "$T/Warren.app" /Applications/ && xattr -dr com.apple.quarantine /Applications/Warren.app && open /Applications/Warren.app</code
          ></pre>
      </details>
    {:else}
      <details>
        <summary>Install the .deb by hand</summary>
        <p>Download the package, then:</p>
        <pre><code
            >sudo apt install ~/Downloads/{item?.file ?? "Warren-VERSION-linux-amd64.deb"}</code
          ></pre>
        <p>apt also installs OpenVPN 2.7 and systemd-resolved, which Warren uses.</p>
      </details>
      <details>
        <summary>I do not see the icon in the top bar</summary>
        <p>
          GNOME shows tray icons only with the AppIndicator extension. Ubuntu has it on. On other GNOME
          systems, install "AppIndicator and KStatusNotifierItem Support".
        </p>
      </details>
    {/if}
    <details>
      <summary>What does the command do?</summary>
      <p>
        It downloads the newest Warren for your system, checks it, stops Warren if it runs, installs
        it and starts it. <a href="/install.sh">Read the script</a>.
      </p>
    </details>
  </section>

  <footer>
    {#if latest && latest.notices.length > 0}
      <p>
        The macOS app includes
        {#each latest.notices as notice, index (notice.name)}{index > 0
            ? index === latest.notices.length - 1
              ? " and "
              : ", "
            : ""}<a href={notice.source}>{notice.name} {notice.version}</a> ({notice.license}){/each}.
        {#if latest.licenses}<a href={latest.licenses}>License texts</a>.{/if}
      </p>
    {/if}
  </footer>
</main>

<style>
  main {
    max-width: 680px;
    margin: 0 auto;
    padding: 32px 16px 48px;
  }
  header {
    margin-bottom: 56px;
  }
  .logo {
    display: block;
    height: 32px;
    width: auto;
  }
  h1 {
    margin: 0 0 16px;
    font-size: clamp(32px, 6vw, 46px);
    line-height: 1.1;
    letter-spacing: -0.02em;
    font-weight: 650;
    text-wrap: balance;
  }
  .lead {
    margin: 0 0 40px;
    max-width: 56ch;
    color: var(--ink-2);
    font-size: 18px;
  }
  h2 {
    margin: 0 0 8px;
    font-size: 20px;
    letter-spacing: -0.01em;
  }
  .card {
    padding: 24px;
    border: 1px solid var(--line);
    border-radius: 16px;
    background: var(--card);
    box-shadow: 0 24px 60px -30px rgba(91, 140, 255, 0.45);
    margin-bottom: 48px;
  }
  .tabs {
    display: inline-flex;
    gap: 4px;
    padding: 4px;
    margin-bottom: 20px;
    border-radius: 10px;
    background: var(--deep);
    border: 1px solid var(--line);
  }
  .tabs button {
    padding: 6px 16px;
    border: 0;
    border-radius: 7px;
    background: none;
    color: var(--ink-2);
    font: 500 14px/1.4 var(--sans);
    cursor: pointer;
  }
  .tabs button.active {
    background: var(--twilight);
    color: var(--ink);
  }
  .tabs button:focus-visible {
    outline: 2px solid var(--glow);
  }
  .needs {
    margin: 0 0 20px;
    color: var(--ink-2);
  }
  .step-label {
    margin: 0 0 8px;
    font-weight: 500;
  }
  .hint {
    margin: 10px 0 0;
    color: var(--ink-3);
    font-size: 14px;
  }
  .download {
    margin-top: 20px;
    padding-top: 16px;
    border-top: 1px solid var(--line);
    color: var(--ink-3);
    font-size: 14px;
  }
  .steps {
    margin: 12px 0 40px;
    padding: 0;
    list-style: none;
    counter-reset: step;
  }
  .steps li {
    position: relative;
    padding: 0 0 16px 40px;
    color: var(--ink-2);
    counter-increment: step;
  }
  .steps li::before {
    content: counter(step);
    position: absolute;
    left: 0;
    top: 0;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    background: var(--twilight);
    color: var(--ink);
    font-size: 13px;
    font-weight: 600;
    line-height: 26px;
    text-align: center;
  }
  .steps strong {
    color: var(--ink);
    font-weight: 600;
  }
  .faq details {
    border-top: 1px solid var(--line);
    padding: 14px 0;
  }
  .faq details:last-child {
    border-bottom: 1px solid var(--line);
  }
  summary {
    cursor: pointer;
    font-weight: 500;
  }
  .faq p {
    margin: 10px 0 0;
    color: var(--ink-2);
  }
  pre {
    margin: 10px 0 0;
    padding: 12px 14px;
    overflow-x: auto;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--deep);
    font: 13px/1.5 var(--mono);
    white-space: pre-wrap;
    word-break: break-all;
  }
  :not(pre) > code {
    font: 0.9em var(--mono);
    color: var(--light);
  }
  footer {
    margin-top: 48px;
    color: var(--ink-3);
    font-size: 13px;
  }
  footer a {
    color: var(--ink-2);
  }
</style>
