// latest.json, which scripts/publish.sh writes to R2: the newest package of each system (linux is the .deb,
// linuxRpm the .rpm) and the open-source parts that the macOS app includes, with where to get their source.
type Package = { version: string; file: string; size: number; sha256: string; published: string };
type Notice = { name: string; version: string; license: string; source: string };
type System = "mac" | "linux" | "linuxRpm";
export type Latest = { [key in System]?: Package } & { notices: Notice[]; licenses?: string };
const packageTexts = ["version", "file", "sha256", "published"];
const noticeTexts = ["name", "version", "license", "source"];

const isFields = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);
function obj(value: unknown, at: string): Record<string, unknown> {
  if (isFields(value)) return value;
  throw new TypeError(`latest.json: ${at} is not an object`);
}
function str(value: unknown, at: string, keys: string[]): string[] {
  const fields = obj(value, at);
  return keys.map((key) => {
    if (typeof fields[key] === "string") return fields[key];
    throw new TypeError(`latest.json: ${at}.${key} is not text`);
  });
}

/** Checks the shape of latest.json, like a schema, and keeps only the known fields. */
export function parseLatest(data: unknown): Latest {
  const root = obj(data, "root");
  const parsePackage = (at: System): Package | undefined => {
    if (root[at] === undefined) return undefined;
    const { size } = obj(root[at], at);
    if (typeof size !== "number") throw new TypeError(`latest.json: ${at}.size is not a number`);
    const [version, file, sha256, published] = str(root[at], at, packageTexts);
    return { version, file, size, sha256, published };
  };
  const { notices = [] } = root; // [] only when the list is missing, not when it is null.
  if (!Array.isArray(notices)) throw new TypeError("latest.json: root.notices is not a list");
  return {
    mac: parsePackage("mac"),
    linux: parsePackage("linux"),
    linuxRpm: parsePackage("linuxRpm"),
    notices: notices.map((item: unknown, index) => {
      const [name, version, license, source] = str(item, `notices[${index}]`, noticeTexts);
      return { name, version, license, source };
    }),
    licenses: root.licenses === undefined ? undefined : str(root, "root", ["licenses"])[0],
  };
}

export async function loadLatest(): Promise<Latest> {
  const response = await fetch("/latest.json", { cache: "no-cache" });
  if (!response.ok) throw new Error(`latest.json: HTTP ${response.status}`);
  return parseLatest(await response.json());
}
