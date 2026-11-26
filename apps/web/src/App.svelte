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
      needs: "For Macs with an M1 chip or newer.",
      bar: "menu bar",
      terminal: "Terminal",
    },
    {
      id: "linux",
      label: "Linux",
      needs: "For Ubuntu 26.04 or newer (amd64).",
      bar: "top bar",
      terminal: "a terminal",
    },
  ];

  /**
   * Writes a time as a menu bar shows it.
   *
   * @example
   * menuBarTime(new Date(2026, 10, 26, 10, 42)); // "Thu 26 Nov  10:42"
   */
  function menuBarTime(now: Date): string {
    const date = now.toLocaleDateString("en-GB", { weekday: "short", day: "numeric", month: "short" });
    const time = now.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" });
    return `${date.replace(",", "")}  ${time}`;
  }

  let system = $state<System>(detectSystem());
  let latest = $state<Latest | null>(null);
  let loadFailed = $state(false);
  let whyIsOpen = $state(false);

  const current = $derived(systems.find((item) => item.id === system) ?? systems[0]);
  const item = $derived(latest ? latest[system] : undefined);
  const command = `curl -fsSL ${location.origin} | sh`;
  const clock = menuBarTime(new Date());

  onMount(async () => {
    try {
      latest = await loadLatest();
    } catch {
      loadFailed = true;
    }
  });
</script>

<div class="page">
  <!-- A picture of the system bar with the Warren menu open. The items are those of build_menu in
       apps/desktop/src-tauri/src/tray.rs. -->
  <div class="bar" class:linux={system === "linux"} aria-hidden="true">
    <div class="bar-in">
      <span class="tray"><span class="glyph"></span></span>
      <span class="clock">{clock}</span>
    </div>
  </div>

  <div class="art" aria-hidden="true">
    <div class="disc"></div>
    <div class="menu">
      <span>Open Warren</span>
      <span>Dark Mode</span>
      <hr />
      <span class="checked">VPN: Office (connected)</span>
      <span>VPN: Staging</span>
      <hr />
      <span>Quit Warren</span>
    </div>
  </div>

  <main>
    <div class="column">
      <header>
        <img class="logo" src="/logo.svg" alt="Warren" width="147" height="32" />
      </header>

      <section class="hero">
        <h1>The VPN client that stays out of your way.</h1>
        <dl class="proofs">
          <dt><b>Under 30&nbsp;MB</b> in the background.</dt>
          <dd>You will forget it is running.</dd>
          <dt><b>Only your domains</b> in the tunnel.</dt>
          <dd>Tailscale and other VPNs keep working.</dd>
        </dl>
      </section>

      <section aria-label="Install">
        <div class="tabs" role="group" aria-label="System">
          {#each systems as option (option.id)}
            <button
              type="button"
              aria-pressed={system === option.id}
              class:active={system === option.id}
              onclick={() => (system = option.id)}>{option.label}</button
            >
          {/each}
        </div>

        <p class="step-label">Open {current.terminal} and paste this line.</p>
        <CopyCommand {command} />
        <div class="hints">
          <p>
            It takes about a minute. To update, paste it again.
            {#if system === "mac"}
              <a href="#why" onclick={() => (whyIsOpen = true)}>Why a command?</a>
            {:else}
              <code>sudo</code> asks for your password.
            {/if}
          </p>
          <p>
            {current.needs}
            {#if item}
              Or download <a href={downloadUrl(item)} download>version {item.version}</a>
              ({item.file.split(".").pop()}, {formatSize(item.size)}).
            {:else if loadFailed}
              The download list did not load. The command still works.
            {:else if latest}
              No package to download yet.
            {:else}
              Loading the download…
            {/if}
          </p>
        </div>
      </section>

      <section aria-labelledby="next-title">
        <h2 id="next-title">After you install</h2>
        <ol class="steps">
          <li>
            <span>
              <strong>Find the rabbit.</strong> Warren has no Dock icon. Look for
              <span class="glyph" role="img" aria-label="a rabbit in a circle"></span> in the {current.bar}.
            </span>
          </li>
          <li>
            <span>
              <strong>Add your profile.</strong> Import an OpenVPN profile (an <code>.ovpn</code> file).
              <small>A Pritunl profile link (URI) works too. Paste it into Warren.</small>
            </span>
          </li>
          <li>
            <span>
              <strong>Connect.</strong> The first time, {current.label} asks for your password. This installs
              the small helper that starts the VPN.
            </span>
          </li>
        </ol>
      </section>

      <section class="faq" aria-labelledby="faq-title">
        <h2 id="faq-title">Questions</h2>
        {#if system === "mac"}
          <details id="why" bind:open={whyIsOpen}>
            <summary>Why a Terminal command, and not a normal download?</summary>
            <p>
              Warren is not signed by Apple yet. macOS marks each file that a browser or Slack
              downloads, and it does not open an unsigned app with that mark. The command downloads
              with <code>curl</code>, which does not add the mark. When the app is signed, a normal
              download will work.
            </p>
          </details>
          <details>
            <summary>Install from the zip by hand</summary>
            <p>
              Download the zip with Chrome or the Slack app (Safari unzips it by itself). Then paste
              this in Terminal:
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
              GNOME shows tray icons only with the AppIndicator extension. Ubuntu has it on. On other
              GNOME systems, install “AppIndicator and KStatusNotifierItem Support”.
            </p>
          </details>
        {/if}
        <details>
          <summary>What does the command do?</summary>
          <p>
            It downloads the newest Warren for your system, checks it, stops Warren if it runs,
            installs it and starts it. <a href="/install.sh">Read the script</a>.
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
        <p>The page is set in Figtree (<a href="/fonts/OFL.txt">SIL Open Font License</a>).</p>
      </footer>
    </div>
  </main>
</div>

<style>
  /* Spacing: 72 between sections, 20 below a heading, 8 to 16 inside a group. */
  .page {
    position: relative;
    min-height: 100vh;
    /* The large mark goes past the right edge. */
    overflow-x: clip;
  }

  /* The mark, in the colour of the text. Two sources: the brand mark and the bolder tray glyph. */
  .glyph,
  .disc {
    background: currentColor;
    mask: url("/tray.svg") center / contain no-repeat;
  }
  .glyph {
    display: inline-block;
    width: 17px;
    height: 17px;
    vertical-align: -3px;
    color: var(--night);
  }

  .bar {
    position: relative;
    z-index: 2;
    height: 28px;
    background: var(--paper-2);
    color: #1b2440;
    font: 500 13px/1 var(--system);
    transition:
      background-color 0.2s,
      color 0.2s;
  }
  .bar-in {
    position: relative;
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 12px;
    height: 100%;
    padding: 0 32px;
  }
  .tray {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 22px;
    border-radius: 5px;
    background: rgb(12 29 94 / 0.12);
  }
  .tray .glyph {
    color: inherit;
    vertical-align: 0;
  }
  .clock {
    white-space: pre;
    font-variant-numeric: tabular-nums;
  }
  /* GNOME: a black bar, with the clock in the middle. */
  .bar.linux {
    background: #1d1d1d;
    color: #f2f2f2;
  }
  .bar.linux .tray {
    background: rgb(255 255 255 / 0.16);
  }
  .bar.linux .clock {
    position: absolute;
    left: 50%;
    transform: translateX(-50%);
  }

  main {
    position: relative;
    max-width: 1104px;
    margin: 0 auto;
    padding: 0 32px;
  }
  /* The bar items, the menu and the mark hang from the right edge of the screen, as on a desktop. */
  .art {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }
  .disc {
    position: absolute;
    top: 136px;
    right: -130px;
    width: 600px;
    aspect-ratio: 1;
    color: var(--sky);
    mask-image: url("/mark.svg");
  }
  .menu {
    position: absolute;
    top: 32px;
    right: 32px;
    display: flex;
    flex-direction: column;
    width: 236px;
    padding: 5px;
    border-radius: 9px;
    background: #fffefb;
    box-shadow:
      0 0 0 0.5px rgb(12 29 94 / 0.16),
      0 14px 32px -14px rgb(12 29 94 / 0.3);
    color: #1b2440;
    font: 13px/1.25 var(--system);
  }
  .menu span {
    position: relative;
    padding: 5px 10px 5px 26px;
  }
  .menu .checked::before {
    content: "✓";
    position: absolute;
    left: 9px;
    font-size: 12px;
  }
  .menu hr {
    width: calc(100% - 20px);
    height: 1px;
    margin: 5px 10px;
    border: 0;
    background: rgb(12 29 94 / 0.1);
  }

  .column {
    position: relative;
    max-width: 540px;
    padding: 40px 0 64px;
  }
  .logo {
    display: block;
    height: 30px;
    width: auto;
  }
  h1 {
    margin: 72px 0 0;
    color: var(--night);
    font-size: clamp(34px, 9vw, 48px);
    font-weight: 600;
    line-height: 1.06;
    letter-spacing: -0.025em;
    text-wrap: balance;
  }
  /* The two reasons to install: a fact with its key words in blue, then what it means. */
  .proofs {
    margin: 32px 0 0;
  }
  .proofs dt {
    color: var(--night);
    font-size: 20px;
    font-weight: 600;
    line-height: 1.35;
    letter-spacing: -0.01em;
  }
  .proofs b {
    color: var(--fact);
    /* A little heavier than the dark words next to it: a lighter colour looks thinner. */
    font-weight: 680;
  }
  .proofs dd {
    margin: 0 0 16px;
    color: var(--ink-2);
  }
  .proofs dd:last-child {
    margin-bottom: 0;
  }
  section + section,
  footer {
    margin-top: 72px;
  }
  h2 {
    margin: 0 0 20px;
    color: var(--night);
    font-size: 20px;
    font-weight: 600;
    line-height: 1.3;
    letter-spacing: -0.01em;
  }

  .tabs {
    display: flex;
    gap: 20px;
  }
  .tabs button {
    padding: 0 0 4px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: none;
    color: var(--ink-2);
    font: 600 20px/1.3 var(--sans);
    letter-spacing: -0.01em;
    cursor: pointer;
    transition:
      color 0.15s,
      border-color 0.15s,
      transform 0.12s;
  }
  .tabs button:hover {
    color: var(--ink);
  }
  .tabs button:active {
    transform: scale(0.96);
  }
  .tabs button.active {
    border-color: var(--night);
    color: var(--night);
  }
  .step-label {
    margin: 20px 0 10px;
  }
  .hints {
    margin-top: 14px;
    color: var(--ink-2);
    font-size: 14px;
  }
  .hints p {
    margin: 0;
  }
  /* A short link stays on one line. */
  .hints a,
  footer a {
    white-space: nowrap;
  }
  .hints p + p {
    margin-top: 4px;
  }

  .steps {
    margin: 0;
    padding: 0;
    list-style: none;
    counter-reset: step;
  }
  .steps li {
    display: grid;
    grid-template-columns: 28px 1fr;
    counter-increment: step;
  }
  .steps li + li {
    margin-top: 14px;
  }
  .steps li::before {
    content: counter(step);
    color: var(--ink-2);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  strong {
    color: var(--night);
    font-weight: 600;
  }
  /* A second way to do the step: quieter, on its own line. */
  .steps small {
    display: block;
    margin-top: 2px;
    color: var(--ink-2);
    font-size: 14px;
  }

  .faq h2 {
    margin-bottom: 12px;
  }
  details {
    scroll-margin-top: 24px;
  }
  summary {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 16px;
    /* The fill on hover goes 10 px past the text on each side, so the text stays on the column edge. */
    margin: 0 -10px;
    padding: 8px 10px;
    border-radius: 8px;
    list-style: none;
    cursor: pointer;
    transition:
      color 0.15s,
      background-color 0.15s;
  }
  summary:hover {
    background: rgb(12 29 94 / 0.05);
  }
  summary::-webkit-details-marker {
    display: none;
  }
  summary::after {
    content: "+";
    color: var(--ink-3);
    font-size: 20px;
    line-height: 1;
    transition: transform 0.25s cubic-bezier(0.3, 1.3, 0.5, 1);
  }
  summary:hover,
  details[open] summary {
    color: var(--night);
  }
  details[open] summary::after {
    transform: rotate(45deg);
  }
  details::details-content {
    block-size: 0;
    overflow: clip;
    transition:
      block-size 0.25s ease,
      content-visibility 0.25s allow-discrete;
  }
  details[open]::details-content {
    block-size: auto;
  }
  details p {
    margin: 4px 0 0;
    color: var(--ink-2);
  }
  details > :last-child {
    margin-bottom: 16px;
  }
  pre {
    margin: 10px 0 0;
    padding: 12px 14px;
    border-radius: 10px;
    background: var(--paper-2);
    color: var(--night);
    font: 13px/1.5 var(--mono);
    white-space: pre-wrap;
    word-break: break-all;
  }
  :not(pre) > code {
    font: 0.9em var(--mono);
    color: var(--night);
  }

  footer {
    color: var(--ink-2);
    font-size: 13px;
  }
  footer p {
    margin: 0;
  }
  footer p + p {
    margin-top: 4px;
  }

  /* No room for the menu next to the text: the mark moves to the corner, behind the heading. */
  @media (max-width: 1119px) {
    .menu {
      display: none;
    }
    .disc {
      top: -102px;
      right: -110px;
      width: 420px;
    }
  }
  @media (max-width: 599px) {
    .bar-in,
    main {
      padding: 0 20px;
    }
    .disc {
      top: -52px;
      right: -70px;
      width: 220px;
    }
    /* Keeps the heading below the mark. */
    h1 {
      margin-top: 80px;
    }
    .column {
      padding-top: 28px;
    }
  }
</style>
