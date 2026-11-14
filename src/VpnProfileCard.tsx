import { observer } from "mobx-react-lite";
import { useId } from "react";
import type { VpnProfile, VpnStatus, VpnStore } from "./vpn-store.ts";

/**
 * Turns a profile status into the text to show.
 *
 * @example
 * describeStatus({ kind: "failed", reason: "Auth failed" }); // "Failed: Auth failed"
 */
function describeStatus(status: VpnStatus): string {
  switch (status.kind) {
    case "off":
      return "Off";
    case "connecting":
      return "Connecting…";
    case "connected":
      return "Connected";
    case "failed":
      return `Failed: ${status.reason}`;
  }
}

/** File picker that imports the chosen .ovpn file as a new profile. */
export const ImportProfile = observer(function ImportProfile({ store }: { store: VpnStore }) {
  const inputId = useId();
  return (
    <div className="vpn-import">
      <label htmlFor={inputId}>Import profile</label>
      <input
        id={inputId}
        className="vpn-import-input"
        type="file"
        accept=".ovpn"
        onChange={(event) => {
          const file = event.currentTarget.files?.[0];
          // Reset so choosing the same file again fires change again.
          event.currentTarget.value = "";
          if (file) void store.importProfile(file);
        }}
      />
    </div>
  );
});

/** One profile: name, status, connect button, DNS servers, warnings and the domain list. */
export const ProfileCard = observer(function ProfileCard({
  store,
  profile,
}: {
  store: VpnStore;
  profile: VpnProfile;
}) {
  const headingId = useId();
  const inputId = useId();
  const { id, status } = profile;
  const isActive = status.kind === "connecting" || status.kind === "connected";

  return (
    <article className="vpn-profile" aria-labelledby={headingId} data-profile={id}>
      <div className="vpn-profile-header">
        <h3 id={headingId}>{id}</h3>
        <span className={`vpn-status vpn-status-${status.kind}`} role="status">
          {describeStatus(status)}
        </span>
        <button
          type="button"
          className="vpn-connect"
          onClick={() => void (isActive ? store.disconnect(id) : store.connect(id))}
        >
          {isActive ? "Disconnect" : "Connect"}
        </button>
      </div>

      {status.kind === "connected" && profile.dnsServers.length > 0 && (
        <p className="vpn-dns">DNS servers: {profile.dnsServers.join(", ")}</p>
      )}

      {profile.skippedRoutes.length > 0 && (
        <ul className="vpn-warnings" aria-label="Skipped routes">
          {profile.skippedRoutes.map((warning) => (
            <li key={warning}>{warning}</li>
          ))}
        </ul>
      )}

      <ul className="vpn-domains" aria-label={`Domains of ${id}`}>
        {profile.domains.map((entry) => (
          <li key={`${entry.source}:${entry.domain}`} className="vpn-domain">
            {entry.source === "company" ? (
              <>
                <label>
                  <input
                    type="checkbox"
                    checked={entry.enabled}
                    onChange={(event) =>
                      void store.setDomainEnabled(id, entry.domain, event.currentTarget.checked)
                    }
                  />
                  <span className="vpn-domain-name">{entry.domain}</span>
                </label>
                <span className="vpn-tag">company</span>
              </>
            ) : (
              <>
                <span className="vpn-domain-name">{entry.domain}</span>
                <button
                  type="button"
                  aria-label={`Remove ${entry.domain}`}
                  onClick={() => void store.removeDomain(id, entry.domain)}
                >
                  Remove
                </button>
              </>
            )}
          </li>
        ))}
      </ul>

      <form
        className="vpn-add-domain"
        onSubmit={(event) => {
          event.preventDefault();
          void store.addDomain(id, store.draftFor(id));
        }}
      >
        <label htmlFor={inputId} className="visually-hidden">
          New domain for {id}
        </label>
        <input
          id={inputId}
          className="vpn-domain-input"
          type="text"
          placeholder="example.com"
          autoComplete="off"
          spellCheck={false}
          value={store.draftFor(id)}
          onChange={(event) => store.setDraft(id, event.currentTarget.value)}
        />
        <button type="submit" className="vpn-add-domain-button">
          Add domain
        </button>
        <button type="button" className="vpn-reset" onClick={() => void store.resetDomains(id)}>
          Reset to company list
        </button>
      </form>
    </article>
  );
});
