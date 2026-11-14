import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { makeAutoObservable } from "mobx";
import { z } from "zod";

const domainSchema = z.object({
  domain: z.string(),
  source: z.enum(["company", "user"]),
  enabled: z.boolean(),
});
export type VpnDomain = z.infer<typeof domainSchema>;

const statusSchema = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("off") }),
  z.object({ kind: z.literal("connecting") }),
  z.object({ kind: z.literal("connected") }),
  z.object({ kind: z.literal("failed"), reason: z.string() }),
]);
export type VpnStatus = z.infer<typeof statusSchema>;

const profileSchema = z.object({
  id: z.string(),
  status: statusSchema,
  dnsServers: z.array(z.string()),
  skippedRoutes: z.array(z.string()),
  domains: z.array(domainSchema),
});
export type VpnProfile = z.infer<typeof profileSchema>;

const viewSchema = z.object({
  error: z.string().nullable(),
  /** True while the core downloads the profiles of a link. */
  importing: z.boolean(),
  profiles: z.array(profileSchema),
});
export type VpnView = z.infer<typeof viewSchema>;

/** One change the user makes to the domain list of a profile. */
export type DomainChange =
  | { kind: "add"; domain: string }
  | { kind: "remove"; domain: string }
  | { kind: "setEnabled"; domain: string; enabled: boolean };

/** The user's changes for one profile, in the shape of the `set_overrides` command. */
export type DomainOverrides = { added: string[]; disabled: string[] };

/**
 * Computes the complete user changes for a profile after one more change.
 * Adding a name that is already in the list only turns it on.
 *
 * @example
 * overridesAfter(
 *   [{ domain: "corp.example", source: "company", enabled: true }],
 *   { kind: "add", domain: "dev.example" },
 * ); // { added: ["dev.example"], disabled: [] }
 */
export function overridesAfter(domains: VpnDomain[], change: DomainChange): DomainOverrides {
  let next: VpnDomain[];
  switch (change.kind) {
    case "add":
      next = domains.some((entry) => entry.domain === change.domain)
        ? domains.map((entry) =>
            entry.domain === change.domain ? { ...entry, enabled: true } : entry,
          )
        : [...domains, { domain: change.domain, source: "user", enabled: true }];
      break;
    case "remove":
      next = domains.filter((entry) => entry.source !== "user" || entry.domain !== change.domain);
      break;
    case "setEnabled":
      next = domains.map((entry) =>
        entry.source === "company" && entry.domain === change.domain
          ? { ...entry, enabled: change.enabled }
          : entry,
      );
      break;
  }
  return {
    added: next.filter((entry) => entry.source === "user").map((entry) => entry.domain),
    disabled: next
      .filter((entry) => entry.source === "company" && !entry.enabled)
      .map((entry) => entry.domain),
  };
}

/** A command for the Rust core, in the exact shape `send_vpn_command` expects. */
type VpnCommand =
  | { cmd: "connect"; profile: string }
  | { cmd: "disconnect"; profile: string }
  | { cmd: "import"; name: string; config: string }
  | { cmd: "import_link"; link: string }
  | { cmd: "remove"; profile: string }
  | ({ cmd: "set_overrides"; profile: string } & DomainOverrides);

/**
 * Mirrors the VPN view of the Rust core and sends the user's commands to it.
 * The core owns the state; every effect comes back as a "vpn-changed" event.
 *
 * @example
 * const store = new VpnStore();
 * await store.start();
 * void store.connect("Staging-Server"); // the core emits "vpn-changed" with status "connecting"
 */
export class VpnStore {
  view: VpnView | undefined = undefined;
  commandError: string | undefined = undefined;
  /** Text typed in the "Add domain" input, for each profile id. */
  domainDrafts = new Map<string, string>();
  /** Text typed in the "Pritunl link" input. */
  linkDraft = "";
  /** The profile for which the page asks "Remove this profile?", if there is one. */
  removalAsked: string | undefined = undefined;

  constructor() {
    makeAutoObservable(this);
  }

  /** Reads the first view from the core and listens for later changes. */
  async start(): Promise<void> {
    // Subscribe first so a change during the get_vpn call is not lost.
    await listen<unknown>("vpn-changed", (event) => {
      const parsed = viewSchema.safeParse(event.payload);
      if (parsed.success) this.setView(parsed.data);
    });
    try {
      const answer = await invoke<unknown>("get_vpn");
      // null means the core has no view yet; the first event will bring it.
      if (answer !== null) this.setView(viewSchema.parse(answer));
    } catch (error) {
      this.setCommandError(error);
    }
  }

  /** Stores a validated view. It clears the link input when an import from a link ends well. */
  setView(view: VpnView): void {
    if (this.view?.importing && !view.importing && !view.error) this.linkDraft = "";
    this.view = view;
  }

  /** Stores the text of the "Pritunl link" input. */
  setLinkDraft(text: string): void {
    this.linkDraft = text;
  }

  /**
   * Asks the core to download and import each profile of the link in the input.
   *
   * @example
   * store.setLinkDraft("pritunl://vpn.example.com/ku/AbCd");
   * await store.importLink(); // the core emits "vpn-changed" with importing: true
   */
  async importLink(): Promise<void> {
    const link = this.linkDraft.trim();
    if (link) await this.send({ cmd: "import_link", link });
  }

  /** Shows the "Remove this profile?" question for a profile, or hides it with `undefined`. */
  askRemoval(profileId: string | undefined): void {
    this.removalAsked = profileId;
  }

  /** Asks the core to delete a saved profile and the user's domain changes for it. */
  async removeProfile(profileId: string): Promise<void> {
    this.askRemoval(undefined);
    await this.send({ cmd: "remove", profile: profileId });
  }

  /** Gives the draft text of the "Add domain" input of a profile. */
  draftFor(profileId: string): string {
    return this.domainDrafts.get(profileId) ?? "";
  }

  /** Stores the draft text of the "Add domain" input of a profile. */
  setDraft(profileId: string, text: string): void {
    this.domainDrafts.set(profileId, text);
  }

  /** Asks the core to start the VPN of a profile. */
  async connect(profileId: string): Promise<void> {
    await this.send({ cmd: "connect", profile: profileId });
  }

  /** Asks the core to stop the VPN of a profile. */
  async disconnect(profileId: string): Promise<void> {
    await this.send({ cmd: "disconnect", profile: profileId });
  }

  /**
   * Sends an .ovpn file to the core as a new profile, named after the file.
   *
   * @example
   * await store.importProfile(file); // "Staging-Server.ovpn" -> profile "Staging-Server"
   */
  async importProfile(file: File): Promise<void> {
    const config = await file.text();
    await this.send({ cmd: "import", name: file.name.replace(/\.ovpn$/i, ""), config });
  }

  /** Turns a company domain on or off. */
  async setDomainEnabled(profileId: string, domain: string, enabled: boolean): Promise<void> {
    await this.changeDomains(profileId, { kind: "setEnabled", domain, enabled });
  }

  /** Adds a user domain (trimmed, lower case) and clears the draft input. Ignores empty text. */
  async addDomain(profileId: string, domain: string): Promise<void> {
    const cleanDomain = domain.trim().toLowerCase();
    if (!cleanDomain) return;
    this.setDraft(profileId, "");
    await this.changeDomains(profileId, { kind: "add", domain: cleanDomain });
  }

  /** Removes a user domain. */
  async removeDomain(profileId: string, domain: string): Promise<void> {
    await this.changeDomains(profileId, { kind: "remove", domain });
  }

  /** Drops all user changes, so the profile uses the company list again. */
  async resetDomains(profileId: string): Promise<void> {
    await this.send({ cmd: "set_overrides", profile: profileId, added: [], disabled: [] });
  }

  /** Sends the complete overrides of a profile after one change to its current domains. */
  private async changeDomains(profileId: string, change: DomainChange): Promise<void> {
    const profile = this.view?.profiles.find((candidate) => candidate.id === profileId);
    if (!profile) return;
    await this.send({
      cmd: "set_overrides",
      profile: profileId,
      ...overridesAfter(profile.domains, change),
    });
  }

  /** Sends one command to the core and keeps the error if the call fails. */
  private async send(command: VpnCommand): Promise<void> {
    try {
      await invoke("send_vpn_command", { command });
      this.setCommandError(undefined);
    } catch (error) {
      this.setCommandError(error);
    }
  }

  /** Stores the message of a failed call, or clears it with `undefined`. */
  private setCommandError(error: unknown): void {
    if (error === undefined) this.commandError = undefined;
    else if (error instanceof Error) this.commandError = error.message;
    // Tauri rejects with the Rust error as a string.
    else this.commandError = typeof error === "string" ? error : JSON.stringify(error);
  }
}

/** The one VPN store for the app. `main.tsx` calls `start()` once. */
export const vpnStore = new VpnStore();
