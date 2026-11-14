import { observer } from "mobx-react-lite";
import { useEffect, useId, useRef, useState } from "react";
import {
  button,
  compact,
  surface,
  textButton,
  textInput,
  spacer,
  visuallyHidden,
} from "./ui.css.ts";
import * as styles from "./vpn.css.ts";
import type { VpnProfile, VpnStore } from "@control-plane/core/vpn-store";

// The plain class names in this file ("vpn-row", "vpn-status", …) are hooks for
// scripts/check_vpn_app.py. The look comes from the vanilla-extract classes.
const statusLabels: Record<VpnProfile["status"]["kind"], string> = {
  off: "Off",
  connecting: "Connecting…",
  connected: "Connected",
  failed: "Failed",
};

/** The "add a profile" bar: import from a Pritunl link, or from an .ovpn file. */
export const AddProfile = observer(function AddProfile({ store }: { store: VpnStore }) {
  const linkId = useId();
  const hintId = useId();
  const fileInput = useRef<HTMLInputElement>(null);
  const isImporting = store.view?.importing ?? false;

  return (
    <section className={`${surface} ${styles.addBar}`} aria-label="Add a profile">
      <form
        className={styles.addForm}
        onSubmit={(event) => {
          event.preventDefault();
          void store.importLink();
        }}
      >
        <label htmlFor={linkId} className={visuallyHidden}>
          Pritunl link
        </label>
        <input
          id={linkId}
          className={textInput.fill}
          type="text"
          placeholder="pritunl://vpn.example.com/ku/…"
          autoComplete="off"
          spellCheck={false}
          aria-describedby={hintId}
          value={store.linkDraft}
          onChange={(event) => store.setLinkDraft(event.currentTarget.value)}
        />
        <button type="submit" className={button.accent} disabled={isImporting}>
          {isImporting ? "Importing…" : "Import link"}
        </button>
      </form>
      <span className={styles.faint}>or</span>
      <button type="button" className={button.fill} onClick={() => fileInput.current?.click()}>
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
      <p id={hintId} className={styles.addHint}>
        A link adds each profile that it holds, and it replaces a profile that has the same name.
      </p>
    </section>
  );
});

/** The domain editor of a profile. It shows only after a click on "Edit". */
export const DomainEditor = observer(function DomainEditor({
  store,
  profile,
  onDone,
}: {
  store: VpnStore;
  profile: VpnProfile;
  onDone: () => void;
}) {
  const inputId = useId();
  const { id } = profile;

  return (
    <div className={styles.editor}>
      <ul aria-label={`Domains of ${id}`}>
        {profile.domains.map((entry) => (
          <li key={`${entry.source}:${entry.domain}`} className={`${styles.domain} vpn-domain`}>
            {entry.source === "company" ? (
              <>
                <label className={styles.domainLabel}>
                  <input
                    type="checkbox"
                    className={styles.checkbox}
                    checked={entry.enabled}
                    onChange={(event) =>
                      void store.setDomainEnabled(id, entry.domain, event.currentTarget.checked)
                    }
                  />
                  <span className={`${styles.domainName} vpn-domain-name`}>{entry.domain}</span>
                </label>
                <span className={`${styles.tag} vpn-tag`}>company</span>
              </>
            ) : (
              <>
                <span className={`${styles.ownDomainName} vpn-domain-name`}>{entry.domain}</span>
                <button
                  type="button"
                  className={textButton.quiet}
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
        className={styles.addDomain}
        onSubmit={(event) => {
          event.preventDefault();
          void store.addDomain(id, store.draftFor(id));
        }}
      >
        <label htmlFor={inputId} className={visuallyHidden}>
          New domain for {id}
        </label>
        <input
          id={inputId}
          className={`${textInput.onInset} vpn-domain-input`}
          type="text"
          placeholder="example.com"
          autoComplete="off"
          spellCheck={false}
          value={store.draftFor(id)}
          onChange={(event) => store.setDraft(id, event.currentTarget.value)}
        />
        <button type="submit" className={`${button.onInset} vpn-add-domain-button`}>
          Add
        </button>
      </form>

      <div className={styles.acts}>
        <button
          type="button"
          className={`${textButton.quiet} vpn-reset`}
          onClick={() => void store.resetDomains(id)}
        >
          Reset to company list
        </button>
        <span className={spacer} />
        <button type="button" className={textButton.accent} onClick={onDone}>
          Done
        </button>
      </div>
    </div>
  );
});

/**
 * Moves the knob of a switch to and fro while `isBusy` is true. When the wait ends, the knob
 * goes from the place where it is to its new side, so it does not jump.
 *
 * @example
 * const knobRef = useKnobMotion(status.kind === "connecting");
 * <span ref={knobRef} className={styles.switchKnob} />
 */
function useKnobMotion(isBusy: boolean) {
  const knobRef = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    const knob = knobRef.current;
    if (!isBusy || !knob || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const left = { transform: "translateX(0)", width: "14px" };
    const right = { transform: `translateX(${styles.knobTravel}px)`, width: "14px" };
    const middle = { transform: `translateX(${styles.knobTravel / 2 - 2}px)`, width: "18px" };
    const loop = knob.animate([left, middle, right], {
      duration: 620,
      iterations: Infinity,
      direction: "alternate",
      easing: "ease-in-out",
    });
    return () => {
      const now = getComputedStyle(knob);
      const from = { transform: now.transform, width: now.width };
      loop.cancel();
      const isOn = knob.parentElement?.getAttribute("aria-checked") === "true";
      knob.animate([from, isOn ? right : left], {
        duration: 460,
        easing: "cubic-bezier(0.3, 1.3, 0.5, 1)",
      });
    };
  }, [isBusy]);
  return knobRef;
}

/**
 * One profile: a row with the name, status, DNS servers and the connect switch. A click on the
 * row opens the details: skipped routes, the domains (quiet text until "Edit") and removal.
 */
export const ProfileCard = observer(function ProfileCard({
  store,
  profile,
}: {
  store: VpnStore;
  profile: VpnProfile;
}) {
  const headingId = useId();
  const detailId = useId();
  const [isOpen, setIsOpen] = useState(false);
  const [isEditing, setIsEditing] = useState(false);
  const { id, status } = profile;
  const isActive = status.kind === "connecting" || status.kind === "connected";
  const enabledDomains = profile.domains.filter((entry) => entry.enabled);
  const offCount = profile.domains.length - enabledDomains.length;
  const switchLooks = {
    off: "off",
    connecting: "busy",
    connected: "on",
    failed: "failed",
  } as const;
  const knobRef = useKnobMotion(status.kind === "connecting");

  return (
    <article className="vpn-profile" aria-labelledby={headingId} data-profile={id}>
      {/* A click anywhere on the row opens it. Keyboard users use the arrow button. */}
      <div
        className={`${isOpen ? styles.row.open : styles.row.closed} vpn-row`}
        onClick={() => setIsOpen(!isOpen)}
      >
        <div className={styles.who}>
          <h3 id={headingId} className={styles.name}>
            {id}
          </h3>
          {status.kind === "failed" && <p className={styles.reason}>{status.reason}</p>}
        </div>
        <span className={`${styles.status[status.kind]} vpn-status`} role="status">
          {statusLabels[status.kind]}
        </span>
        <span className={styles.dns}>
          {status.kind === "connected" && profile.dnsServers.length > 0
            ? profile.dnsServers.join(", ")
            : "—"}
        </span>
        <button
          type="button"
          role="switch"
          aria-checked={isActive}
          aria-label={`${id} VPN`}
          className={`${styles.connectSwitch[switchLooks[status.kind]]} vpn-connect`}
          onClick={(event) => {
            event.stopPropagation();
            void (isActive ? store.disconnect(id) : store.connect(id));
          }}
        >
          <span ref={knobRef} className={styles.switchKnob} />
        </button>
        <button
          type="button"
          className={styles.detailToggle}
          aria-expanded={isOpen}
          aria-controls={detailId}
          aria-label={`Details of ${id}`}
        />
      </div>

      {isOpen && (
        <dl className={styles.detail} id={detailId}>
          {profile.skippedRoutes.length > 0 && (
            <>
              <dt className={styles.term}>Skipped routes</dt>
              <dd className={styles.value}>
                <ul className={styles.warnings}>
                  {profile.skippedRoutes.map((warning) => (
                    <li key={warning}>{warning}</li>
                  ))}
                </ul>
              </dd>
            </>
          )}

          <dt className={styles.term}>Domains</dt>
          <dd className={styles.value}>
            {isEditing ? (
              <DomainEditor store={store} profile={profile} onDone={() => setIsEditing(false)} />
            ) : (
              <>
                {enabledDomains.length > 0 ? (
                  enabledDomains.map((entry) => entry.domain).join(", ")
                ) : (
                  <span className={styles.faint}>None. No name uses this VPN.</span>
                )}
                {offCount > 0 && <span className={styles.faint}> · {offCount} off</span>}
                <button
                  type="button"
                  className={`${textButton.accent} ${styles.afterText} vpn-edit`}
                  aria-label={`Edit the domains of ${id}`}
                  onClick={() => setIsEditing(true)}
                >
                  Edit
                </button>
              </>
            )}
          </dd>

          <dt className={styles.term}>Profile</dt>
          <dd className={`${styles.value} ${styles.acts}`}>
            {store.removalAsked === id ? (
              <>
                <span>Remove this profile and its saved keys?</span>
                <button
                  type="button"
                  className={`${button.onInset} ${compact}`}
                  onClick={() => store.askRemoval(undefined)}
                >
                  Cancel
                </button>
                <button
                  type="button"
                  className={`${button.danger} ${compact}`}
                  onClick={() => void store.removeProfile(id)}
                >
                  Remove
                </button>
              </>
            ) : (
              <>
                <button
                  type="button"
                  className={textButton.danger}
                  disabled={isActive}
                  onClick={() => store.askRemoval(id)}
                >
                  Remove profile
                </button>
                {isActive && <span className={styles.faint}>Disconnect first.</span>}
              </>
            )}
          </dd>
        </dl>
      )}
    </article>
  );
});
