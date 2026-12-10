import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { makeAutoObservable } from "mobx";
import { z } from "zod";

const domainSchema = z.object({
  domain: z.string(),
  source: z.enum(["company", "user"]),
  enabled: z.boolean(),
});
const statusSchema = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("off") }),
  z.object({ kind: z.literal("connecting") }),
  z.object({ kind: z.literal("connected") }),
  z.object({ kind: z.literal("failed"), reason: z.string() }),
]);
const profileSchema = z.object({
  id: z.string(),
  status: statusSchema,
  dnsServers: z.array(z.string()),
  skippedRoutes: z.array(z.string()),
  domains: z.array(domainSchema),
});
const viewSchema = z.object({
  error: z.string().nullable(),
  importing: z.boolean(),
  profiles: z.array(profileSchema),
});

export type VpnDomain = z.infer<typeof domainSchema>;
export type VpnStatus = z.infer<typeof statusSchema>;
export type VpnProfile = z.infer<typeof profileSchema>;
export type VpnView = z.infer<typeof viewSchema>;
export type DomainChange =
  | { kind: "add"; domain: string }
  | { kind: "remove"; domain: string }
  | { kind: "setEnabled"; domain: string; enabled: boolean };
export type DomainOverrides = { added: string[]; disabled: string[] };

type VpnCommand =
  | { cmd: "connect" | "disconnect" | "remove"; profile: string }
  | { cmd: "import"; name: string; config: string }
  | { cmd: "import_link"; link: string }
  | ({ cmd: "set_overrides"; profile: string } & DomainOverrides);

// Computes complete user overrides after one change. Adding an existing name just enables it.
export function overridesAfter(domains: VpnDomain[], change: DomainChange): DomainOverrides {
  let next: VpnDomain[];
  if (change.kind === "add") {
    next = domains.some((e) => e.domain === change.domain)
      ? domains.map((e) => (e.domain === change.domain ? { ...e, enabled: true } : e))
      : [...domains, { domain: change.domain, source: "user", enabled: true }];
  } else if (change.kind === "remove") {
    next = domains.filter((e) => e.source !== "user" || e.domain !== change.domain);
  } else {
    next = domains.map((e) => (e.domain === change.domain ? { ...e, enabled: change.enabled } : e));
  }
  return {
    added: next.filter((e) => e.source === "user").map((e) => e.domain),
    disabled: next.filter((e) => !e.enabled).map((e) => e.domain),
  };
}

// Mirrors the Rust core's VPN view and sends commands; every effect arrives as a "vpn-changed" event.
export class VpnStore {
  view: VpnView | undefined = undefined;
  commandError: string | undefined = undefined;
  domainDrafts = new Map<string, string>();
  linkDraft = "";
  removalAsked: string | undefined = undefined;

  constructor() {
    makeAutoObservable(this);
  }

  async start(): Promise<void> {
    // Subscribe first so a change during get_vpn is not lost.
    await listen<unknown>("vpn-changed", (event) => {
      const parsed = viewSchema.safeParse(event.payload);
      if (parsed.success) this.setView(parsed.data);
    });
    try {
      const answer = await invoke<unknown>("get_vpn");
      if (answer !== null) this.setView(viewSchema.parse(answer));
    } catch (error) {
      this.setCommandError(error);
    }
  }

  setView(view: VpnView): void {
    if (this.view?.importing && !view.importing && !view.error) this.linkDraft = "";
    this.view = view;
  }

  setLinkDraft(text: string): void {
    this.linkDraft = text;
  }

  async importLink(): Promise<void> {
    const link = this.linkDraft.trim();
    if (link) await this.send({ cmd: "import_link", link });
  }

  askRemoval(profileId: string | undefined): void {
    this.removalAsked = profileId;
  }

  async removeProfile(profileId: string): Promise<void> {
    this.askRemoval(undefined);
    await this.send({ cmd: "remove", profile: profileId });
  }

  draftFor(profileId: string): string {
    return this.domainDrafts.get(profileId) ?? "";
  }

  setDraft(profileId: string, text: string): void {
    this.domainDrafts.set(profileId, text);
  }

  connect = (profile: string) => this.send({ cmd: "connect", profile });
  disconnect = (profile: string) => this.send({ cmd: "disconnect", profile });
  resetDomains = (profile: string) =>
    this.send({ cmd: "set_overrides", profile, added: [], disabled: [] });

  async importProfile(file: File): Promise<void> {
    const config = await file.text();
    await this.send({ cmd: "import", name: file.name.replace(/\.ovpn$/i, ""), config });
  }

  setDomainEnabled(profileId: string, domain: string, enabled: boolean): Promise<void> {
    return this.changeDomains(profileId, { kind: "setEnabled", domain, enabled });
  }

  async addDomain(profileId: string, domain: string): Promise<void> {
    const clean = domain.trim().toLowerCase();
    if (!clean) return;
    this.setDraft(profileId, "");
    await this.changeDomains(profileId, { kind: "add", domain: clean });
  }

  removeDomain(profileId: string, domain: string): Promise<void> {
    return this.changeDomains(profileId, { kind: "remove", domain });
  }

  private async changeDomains(profileId: string, change: DomainChange): Promise<void> {
    const profile = this.view?.profiles.find((p) => p.id === profileId);
    if (profile) {
      await this.send({
        cmd: "set_overrides",
        profile: profileId,
        ...overridesAfter(profile.domains, change),
      });
    }
  }

  private async send(command: VpnCommand): Promise<void> {
    try {
      await invoke("send_vpn_command", { command });
      this.setCommandError(undefined);
    } catch (error) {
      this.setCommandError(error);
    }
  }

  private setCommandError(error: unknown): void {
    if (error === undefined) this.commandError = undefined;
    else if (error instanceof Error) this.commandError = error.message;
    // Tauri rejects with the Rust error as a string.
    else this.commandError = typeof error === "string" ? error : JSON.stringify(error);
  }
}

export const vpnStore = new VpnStore();
