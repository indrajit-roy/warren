import { observer } from "mobx-react-lite";
import { useEffect, useRef, useState } from "react";
import { button, foot, pageHead, spacer, surface } from "./ui.css.ts";
import * as styles from "./vpn.css.ts";
import { AddProfile, ProfileCard } from "./VpnProfileCard.tsx";
import type { VpnStore } from "@control-plane/core/vpn-store";

/** The VPN page: the title with "Add profile", errors, the "add" bar, and one row per profile. */
export const VpnSection = observer(function VpnSection({ store }: { store: VpnStore }) {
  const [isAdding, setIsAdding] = useState(false);
  const { view } = store;
  const hasNoProfiles = view?.profiles.length === 0;
  const addBlock = useRef<HTMLDivElement>(null);

  // After a click on "Add profile", the link field is ready for typing.
  useEffect(() => {
    if (isAdding) addBlock.current?.querySelector("input")?.focus({ preventScroll: true });
  }, [isAdding]);

  return (
    <section className="vpn" aria-labelledby="vpn-heading">
      <div className={pageHead}>
        <h2 id="vpn-heading">VPN profiles</h2>
        <span className={spacer} />
        {!hasNoProfiles && (
          <button
            type="button"
            className={isAdding ? button.fill : button.accent}
            aria-expanded={isAdding}
            onClick={() => setIsAdding(!isAdding)}
          >
            {isAdding ? "Close" : "Add profile"}
          </button>
        )}
      </div>

      {view?.error && <p role="alert">{view.error}</p>}
      {store.commandError && <p role="alert">VPN command failed: {store.commandError}</p>}
      <div
        ref={addBlock}
        className={isAdding || hasNoProfiles ? styles.reveal.open : styles.reveal.closed}
        inert={!(isAdding || hasNoProfiles)}
      >
        <div className={styles.revealContent}>
          <AddProfile store={store} />
        </div>
      </div>

      <div className={`${surface} ${styles.list}`}>
        <div className={styles.columns} aria-hidden="true">
          <span>Profile</span>
          <span>Status</span>
          <span className={styles.wideOnly}>DNS server</span>
        </div>
        {!view && (
          <p role="status" className={styles.listNote}>
            Loading VPN profiles…
          </p>
        )}
        {hasNoProfiles && (
          <p className={styles.listNote}>
            No profiles yet. Paste a Pritunl link or choose a file above.
          </p>
        )}
        {view?.profiles.map((profile) => (
          <ProfileCard key={profile.id} store={store} profile={profile} />
        ))}
      </div>
      <p className={foot}>
        A name that ends in a domain of a profile uses the VPN of that profile. All other names use
        your normal DNS.
      </p>
    </section>
  );
});
