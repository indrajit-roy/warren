import { observer } from "mobx-react-lite";
import { ReleaseList } from "./ReleaseList.tsx";
import { ThemeToggle } from "./ThemeToggle.tsx";
import type { ThemeStore } from "./theme-store.ts";
import { VpnSection } from "./VpnSection.tsx";
import type { VpnStore } from "./vpn-store.ts";

/** The main window: header with the theme toggle, then the VPN section and the releases list. */
export const App = observer(function App({
  themeStore,
  vpnStore,
}: {
  themeStore: ThemeStore;
  vpnStore: VpnStore;
}) {
  return (
    <main className="app">
      <header className="app-header">
        <h1>Control Plane</h1>
        <ThemeToggle store={themeStore} />
      </header>
      {themeStore.error && <p role="alert">Theme error: {themeStore.error}</p>}
      <VpnSection store={vpnStore} />
      <ReleaseList />
    </main>
  );
});
