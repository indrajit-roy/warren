import { observer } from "mobx-react-lite";
import { useId, useRef } from "react";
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

/** The "Add a profile" panel: import from a Pritunl link, or from an .ovpn file. */
export const AddProfile = observer(function AddProfile({ store }: { store: VpnStore }) {
  const headingId = useId();
  const linkId = useId();
  const hintId = useId();
  const fileInput = useRef<HTMLInputElement>(null);
  const isImporting = store.view?.importing ?? false;

  return (
    <section className="vpn-add" aria-labelledby={headingId}>
      <h3 id={headingId}>Add a profile</h3>

      <form
        className="vpn-add-way"
        onSubmit={(event) => {
          event.preventDefault();
          void store.importLink();
        }}
      >
        <label htmlFor={linkId}>From a Pritunl link</label>
        <div className="vpn-row">
          <input
            id={linkId}
            className="vpn-text-input"
            type="text"
            placeholder="pritunl://vpn.example.com/ku/…"
            autoComplete="off"
            spellCheck={false}
            aria-describedby={hintId}
            value={store.linkDraft}
            onChange={(event) => store.setLinkDraft(event.currentTarget.value)}
          />
          <button type="submit" className="button-primary" disabled={isImporting}>
            {isImporting ? "Importing…" : "Import"}
          </button>
        </div>
        <p id={hintId} className="vpn-hint">
          Paste the temporary profile link from your Pritunl page. It adds each profile of the link,
          and it replaces a profile that has the same name.
        </p>
      </form>

      <div className="vpn-add-way">
        <span>From a file</span>
        <div className="vpn-row">
          <button type="button" onClick={() => fileInput.current?.click()}>
            Choose an .ovpn file…
          </button>
          <input
            ref={fileInput}
            type="file"
            accept=".ovpn"
            hidden
            onChange={(event) => {
              const file = event.currentTarget.files?.[0];
              // Reset so choosing the same file again fires change again.
              event.currentTarget.value = "";
              if (file) void store.importProfile(file);
            }}
          />
        </div>
      </div>
    </section>
  );
});

/** One profile: name, status, connect button, DNS servers, warnings, the domain list and removal. */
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
          className={`vpn-connect ${isActive ? "" : "button-primary"}`}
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

      <h4 className="vpn-label">Domains that use this VPN</h4>
      {profile.domains.length === 0 && (
        <p className="vpn-hint">No domains yet. Add one, or no name uses this VPN.</p>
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
          className="vpn-domain-input vpn-text-input"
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
      </form>

      <div className="vpn-profile-footer">
        <button type="button" className="vpn-reset" onClick={() => void store.resetDomains(id)}>
          Reset to company list
        </button>
        {store.removalAsked === id ? (
          <div className="vpn-row" role="group" aria-label={`Remove ${id}?`}>
            <span>Remove {id} and its saved keys?</span>
            <button type="button" onClick={() => store.askRemoval(undefined)}>
              Cancel
            </button>
            <button
              type="button"
              className="button-danger vpn-remove-confirm"
              onClick={() => void store.removeProfile(id)}
            >
              Remove
            </button>
          </div>
        ) : (
          <button
            type="button"
            className="button-danger vpn-remove"
            disabled={isActive}
            title={isActive ? "Disconnect before you remove this profile" : undefined}
            onClick={() => store.askRemoval(id)}
          >
            Remove profile
          </button>
        )}
      </div>
    </article>
  );
});
