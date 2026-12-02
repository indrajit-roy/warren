<script lang="ts">
  // The download page: the install command for the person's system, the direct download,
  // the first steps in the app, and the open-source notices.
  import { onMount } from "svelte";
  import CopyCommand from "./CopyCommand.svelte";
  import { loadLatest, type Latest } from "./release";
  import { detectSystem, type System } from "./system";

  const systems: {
    id: System;
    label: string;
    needs: string;
    bar: string;
    terminal: string;
    /** What happens at the first connect. */
    helper: string;
  }[] = [
    {
      id: "mac",
      label: "macOS",
      needs: "For Macs with an M1 chip or newer.",
      bar: "menu bar",
      terminal: "Terminal",
      helper:
        "The first time, macOS asks for your password. This installs the small helper that starts the VPN.",
    },
    {
      id: "linux",
      label: "Linux",
      needs: "For Ubuntu 24.04 or newer, Debian 13, and Fedora 43 or newer (amd64).",
      bar: "top bar",
      terminal: "a terminal",
      helper: "The install command already set up the small helper that starts the VPN.",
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
  let whyIsOpen = $state(false);

  const current = $derived(systems.find((item) => item.id === system) ?? systems[0]);
  const command = `curl -fsSL ${location.origin} | sh`;
  const clock = menuBarTime(new Date());

  onMount(async () => {
    try {
      latest = await loadLatest();
    } catch {
      // The release file gives only the notices in the footer. The page works without it.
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
    <!-- The large mark, drawn here and not from a file, so that the ears can move. The rabbit is
         the page colour on top of the disc. The shapes are those of brand/mark.svg. -->
    <svg class="disc" viewBox="5 5 90 90">
      <clipPath id="opening"><circle cx="50" cy="50" r="45" /></clipPath>
      <circle cx="50" cy="50" r="45" />
      <g clip-path="url(#opening)">
        <g class="ear left"><ellipse cx="41" cy="50" rx="8" ry="19" transform="rotate(-10 41 50)" /></g>
        <g class="ear right"><ellipse cx="59" cy="50" rx="8" ry="19" transform="rotate(10 59 50)" /></g>
        <circle cx="50" cy="86" r="21" />
      </g>
    </svg>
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
          <div>
            <dt><b>Under 30&nbsp;MB</b> in the background.</dt>
            <dd>You will forget it is running.</dd>
          </div>
          <div>
            <dt><b>Only your domains</b> in the tunnel.</dt>
            <dd>Tailscale and other VPNs still work.</dd>
          </div>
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
              <strong>Connect.</strong> {current.helper}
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
        {:else}
          <details>
            <summary>I do not see the icon in the top bar</summary>
            <p>
              GNOME shows tray icons only with the AppIndicator extension. Ubuntu has it on. On
              Fedora, the install command turns it on: log out and in once. On other GNOME systems,
              install “AppIndicator and KStatusNotifierItem Support”.
            </p>
          </details>
          <details>
            <summary>The install command stops and talks about systemd-resolved</summary>
            <p>
              Warren sends the company domains of each VPN to its DNS server through
              systemd-resolved. Ubuntu and Fedora use it from the start. Debian does not. The
              command does not change how your whole system finds names by itself: it shows the
              commands that turn systemd-resolved on.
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

  /* The tray glyph, in the colour of the text. */
  .glyph {
    background: currentColor;
    mask: url("/tray.svg") center / contain no-repeat;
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
    /* The px values are the look on a 1512px laptop screen. On a wider screen the mark grows with
       the screen width (vw = px / 15.12), so it takes the same part of the screen as there. */
    top: max(136px, 9vw);
    right: min(-130px, -8.6vw);
    width: max(600px, 39.68vw);
    aspect-ratio: 1;
    fill: var(--sky);
  }
  .disc g {
    fill: var(--paper);
  }
  /* Every 9 seconds the right ear swings out and settles, and the left ear follows. An ear turns
     around its base, where it meets the head. The first time is about 3 seconds after the page
     opens. */
  .ear {
    /* Not the short form "animation": it has no name here, and the build then makes it "none". */
    animation-duration: 9s;
    animation-timing-function: cubic-bezier(0.45, 0, 0.3, 1);
    animation-delay: -5s;
    animation-iteration-count: infinite;
  }
  .ear.right {
    transform-origin: 55.7px 68.7px;
    animation-name: ear-swing;
  }
  .ear.left {
    transform-origin: 44.3px 68.7px;
    animation-name: ear-follow;
  }
  @keyframes ear-swing {
    0%,
    85.8% {
      transform: rotate(0);
    }
    90.7% {
      transform: rotate(14deg);
    }
    95.1% {
      transform: rotate(-3deg);
    }
    97.8% {
      transform: rotate(1deg);
    }
    100% {
      transform: rotate(0);
    }
  }
  @keyframes ear-follow {
    0%,
    88.4% {
      transform: rotate(0);
    }
    92.9% {
      transform: rotate(-10deg);
    }
    96.9% {
      transform: rotate(2deg);
    }
    100% {
      transform: rotate(0);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .ear {
      animation: none;
    }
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
  /* The two reasons to install, each on a tile of clear glass. A tile has two tones only: the key
     words in blue, and grey for the rest. The tiles are side by side, and the text sizes are set
     so that each line of a tile stays one line in the 540 px column. */
  .proofs {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
    margin: 36px 0 0;
  }
  .proofs div {
    padding: 15px 14px 16px;
    border-radius: 18px;
    /* Liquid glass: the page shows through the middle of the tile. */
    background: linear-gradient(
      135deg,
      rgb(255 255 255 / 0.7),
      rgb(255 255 255 / 0.2) 48%,
      rgb(255 255 255 / 0.45)
    );
    /* A bright rim, strongest at the top left, and a soft light in the mark colour inside the
       lower edge. No outline and no drop shadow. */
    box-shadow:
      inset 1.5px 1.5px 1px -0.5px #fff,
      inset -1px -1px 1px -0.5px rgb(255 255 255 / 0.7),
      inset 0 0 0 1px rgb(255 255 255 / 0.4),
      inset 0 -10px 16px -12px var(--sky);
  }
  .proofs dt {
    color: var(--ink-2);
    font-size: 16px;
    font-weight: 500;
    line-height: 1.4;
    letter-spacing: -0.01em;
  }
  .proofs b {
    color: var(--fact);
    font-weight: 600;
  }
  .proofs dd {
    margin: 2px 0 0;
    color: var(--ink-2);
    font-size: 14px;
    text-wrap: pretty;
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
  code {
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

  /* Tablet: no room for the menu next to the text. The mark stays as on desktop. */
  @media (max-width: 1119px) {
    .menu {
      display: none;
    }
  }
  @media (max-width: 799px) {
    .bar-in,
    main {
      padding: 0 20px;
    }
    /* The look of a 390px phone (top -52px, right -70px, width 220px), in proportion to the
       screen width, so the mark has the same size and place on every phone. */
    .disc {
      top: -13.33vw;
      right: -17.95vw;
      width: 56.41vw;
    }
    /* Keeps the heading below the mark: the mark ends at 43.08vw, and the heading starts 88px
       below the top of the page before this margin (80px on a 390px phone). */
    h1 {
      margin-top: calc(43.08vw - 88px);
    }
    .proofs {
      grid-template-columns: 1fr;
    }
    .column {
      padding-top: 28px;
    }
  }
</style>
