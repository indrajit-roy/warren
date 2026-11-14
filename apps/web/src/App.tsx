import { observer } from "mobx-react-lite";
import { useState } from "react";
import * as styles from "./App.css.ts";
import { ReleaseList } from "./ReleaseList.tsx";
import { ThemeToggle } from "./ThemeToggle.tsx";
import type { ThemeStore } from "@control-plane/core/theme-store";
import { spacer } from "./ui.css.ts";
import { VpnSection } from "./VpnSection.tsx";
import type { VpnStore } from "@control-plane/core/vpn-store";

const tabs = [
  { id: "vpn", label: "VPN" },
  { id: "releases", label: "Releases" },
] as const;
type TabId = (typeof tabs)[number]["id"];

/** The main window: a top bar with the tabs, the VPN count and the theme toggle, then one page. */
export const App = observer(function App({
  themeStore,
  vpnStore,
}: {
  themeStore: ThemeStore;
  vpnStore: VpnStore;
}) {
  const [openTab, setOpenTab] = useState<TabId>("vpn");
  const profiles = vpnStore.view?.profiles ?? [];
  const connectedCount = profiles.filter((profile) => profile.status.kind === "connected").length;

  return (
    <main className={`${styles.app} app`}>
      <header className={styles.bar}>
        <h1>Control Plane</h1>
        <nav className={styles.tabs} role="tablist">
          {tabs.map((tab) => (
            <button
              key={tab.id}
              type="button"
              role="tab"
              className={styles.tab}
              aria-selected={openTab === tab.id}
              aria-controls={`page-${tab.id}`}
              onClick={() => setOpenTab(tab.id)}
            >
              {tab.label}
            </button>
          ))}
        </nav>
        <span className={spacer} />
        {profiles.length > 0 && (
          <span className={connectedCount > 0 ? styles.health.up : styles.health.idle}>
            {connectedCount} of {profiles.length} connected
          </span>
        )}
        <ThemeToggle store={themeStore} />
      </header>
      {themeStore.error && <p role="alert">Theme error: {themeStore.error}</p>}
      {/* Both pages stay loaded, so a change of tab keeps their state. */}
      <div id="page-vpn" role="tabpanel" hidden={openTab !== "vpn"}>
        <VpnSection store={vpnStore} />
      </div>
      <div id="page-releases" role="tabpanel" hidden={openTab !== "releases"}>
        <ReleaseList />
      </div>
    </main>
  );
});
