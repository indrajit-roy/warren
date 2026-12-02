import * as z from "zod/mini";

/** One package of one system in latest.json. */
const packageSchema = z.object({
  version: z.string(),
  file: z.string(),
  size: z.number(),
  sha256: z.string(),
  published: z.string(),
});

/** An open-source part that the macOS app includes, with where to get its source. */
const noticeSchema = z.object({
  name: z.string(),
  version: z.string(),
  license: z.string(),
  source: z.string(),
});

/** latest.json, which scripts/publish.sh writes to R2 at each release. */
export const latestSchema = z.object({
  mac: z.optional(packageSchema),
  /** The .deb for Ubuntu and Debian. */
  linux: z.optional(packageSchema),
  /** The .rpm for Fedora, Silverblue and Bazzite. */
  linuxRpm: z.optional(packageSchema),
  notices: z._default(z.array(noticeSchema), []),
  licenses: z.optional(z.string()),
});

export type Latest = z.infer<typeof latestSchema>;

/**
 * Gets the newest release from the site and checks its shape.
 *
 * @example
 * const latest = await loadLatest();
 * latest.mac?.version; // "0.1.0"
 */
export async function loadLatest(): Promise<Latest> {
  const response = await fetch("/latest.json", { cache: "no-cache" });
  if (!response.ok) throw new Error(`latest.json: HTTP ${response.status}`);
  const body: unknown = await response.json();
  return latestSchema.parse(body);
}
