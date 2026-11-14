import { observer } from "mobx-react-lite";
import { AddProfile, ProfileCard } from "./VpnProfileCard.tsx";
import type { VpnStore } from "./vpn-store.ts";

/** The VPN section: split-DNS hint, errors, one card per profile, and the "Add a profile" panel. */
export const VpnSection = observer(function VpnSection({ store }: { store: VpnStore }) {
  const { view } = store;
  return (
    <section className="vpn" aria-labelledby="vpn-heading">
      <h2 id="vpn-heading">VPN</h2>
      <p className="vpn-hint">
        Names that end in a domain below are looked up through that profile's VPN. All other names
        use your normal DNS.
      </p>

      {view?.error && <p role="alert">{view.error}</p>}
      {store.commandError && <p role="alert">VPN command failed: {store.commandError}</p>}
      {!view && <p role="status">Loading VPN profiles…</p>}
      {view && view.profiles.length === 0 && (
        <p className="vpn-empty">No VPN profiles yet. Add one below.</p>
      )}
      {view?.profiles.map((profile) => (
        <ProfileCard key={profile.id} store={store} profile={profile} />
      ))}
      <AddProfile store={store} />
    </section>
  );
});
