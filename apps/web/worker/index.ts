// The Worker of https://warren.naru.fyi, only for the paths in `run_worker_first` (wrangler.jsonc): / (the page, or
// the install script for curl and wget), /install.sh, /latest.json (from scripts/publish.sh), /download/<name> (a
// redirect to the newest package; linux is the .deb) and <name>.sha256, and /releases/..., /sources/... (from R2).
import { parseLatest } from "../src/release";

type Env = { ASSETS: Fetcher; RELEASES: R2Bucket };
// The names in /download/<name>, each with its key in latest.json.
const packageKeys = new Map<string, "mac" | "linux" | "linuxRpm">([
  ["mac", "mac"],
  ["linux", "linux"],
  ["linux-deb", "linux"],
  ["linux-rpm", "linuxRpm"],
]);
const notFound = (text = "Not found\n") => new Response(text, { status: 404 });
const textHeaders = (cache: string) => ({
  "content-type": "text/plain; charset=utf-8",
  "cache-control": cache,
});

// Sends a file from R2, with range and "not modified" support.
async function serveObject(env: Env, request: Request, key: string): Promise<Response> {
  const object = await env.RELEASES.get(key, { range: request.headers, onlyIf: request.headers });
  if (!object) return notFound();
  const { size, range } = object;
  const headers = new Headers({ etag: object.httpEtag, "accept-ranges": "bytes" });
  object.writeHttpMetadata(headers);
  if (!("body" in object)) return new Response(null, { status: 304, headers });
  if (request.method === "HEAD") {
    headers.set("content-length", String(size));
    return new Response(null, { headers });
  }
  if (!range || !request.headers.has("range")) return new Response(object.body, { headers });
  const offset = "suffix" in range ? size - range.suffix : (range.offset ?? 0);
  const length = "length" in range ? (range.length ?? size - offset) : size - offset;
  headers.set("content-range", `bytes ${offset}-${offset + length - 1}/${size}`);
  return new Response(object.body, { status: 206, headers });
}

async function serveDownload(env: Env, url: URL): Promise<Response> {
  const name = url.pathname.slice("/download/".length);
  const packageName = name.replace(/\.sha256$/, "");
  const key = packageKeys.get(packageName);
  if (!key) return notFound();
  const latest = await env.RELEASES.get("latest.json");
  const entry = latest && parseLatest(await latest.json())[key];
  if (!entry) return notFound(`No Warren package for ${packageName} yet.\n`);
  if (name.endsWith(".sha256"))
    return new Response(`${entry.sha256}\n`, { headers: textHeaders("no-store") });
  const location = new URL(`/releases/${entry.version}/${entry.file}`, url).href;
  return new Response(null, { status: 302, headers: { location, "cache-control": "no-store" } });
}

export default {
  async fetch(request, env): Promise<Response> {
    const url = new URL(request.url);
    const path = url.pathname;
    // The script shows as text in a browser too, so people can read it before they run it.
    const isCli = /^(curl|wget)\//i.test(request.headers.get("user-agent") ?? "");
    if (path === "/install.sh" || (path === "/" && isCli)) {
      const script = await env.ASSETS.fetch(new Request(new URL("/install.sh", url)));
      return new Response(script.body, { status: script.status, headers: textHeaders("no-cache") });
    }
    const fromR2 = path === "/latest.json" || /^\/(releases|sources)\//.test(path);
    if (fromR2) return serveObject(env, request, decodeURIComponent(path.slice(1)));
    if (path.startsWith("/download/")) return serveDownload(env, url);
    return env.ASSETS.fetch(request);
  },
} satisfies ExportedHandler<Env>;
