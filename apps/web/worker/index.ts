/**
 * The Worker of https://warren.naru.fyi. It runs only for the paths in `run_worker_first`
 * (wrangler.jsonc); all other paths are files of the page in dist/.
 *
 *   /                       the page, or the install script when curl or wget asks
 *   /install.sh             the install script, as text
 *   /latest.json            the newest release (written by scripts/publish.sh)
 *   /download/mac           goes to the newest macOS zip
 *   /download/linux.sha256  the SHA-256 of the newest Linux package, for the install script
 *   /releases/..., /sources/...  files from the R2 bucket
 */
import { latestSchema, type Latest } from "../src/release";

interface Env {
  ASSETS: Fetcher;
  RELEASES: R2Bucket;
}

/** The systems that have a package. */
type System = "mac" | "linux";

/** Tells if a name from the address is a system that has a package. */
function isSystem(name: string): name is System {
  return name === "mac" || name === "linux";
}

/**
 * Tells if a terminal program, not a browser, asks for the page.
 *
 * @example
 * isTerminal(new Request("https://warren.naru.fyi", { headers: { "user-agent": "curl/8.7.1" } })); // true
 */
function isTerminal(request: Request): boolean {
  return /^(curl|wget)\//i.test(request.headers.get("user-agent") ?? "");
}

/** Reads latest.json from R2 and checks its shape. Gives null when nothing is published yet. */
async function readLatest(env: Env): Promise<Latest | null> {
  const object = await env.RELEASES.get("latest.json");
  if (!object) return null;
  return latestSchema.parse(await object.json());
}

/**
 * Sends a file from R2, with range and "not modified" support.
 *
 * @example
 * serveObject(env, request, "releases/0.1.0/Warren-0.1.0-mac-arm64.zip");
 */
async function serveObject(env: Env, request: Request, key: string): Promise<Response> {
  const object = await env.RELEASES.get(key, { range: request.headers, onlyIf: request.headers });
  if (!object) return new Response("Not found\n", { status: 404 });
  const headers = new Headers();
  object.writeHttpMetadata(headers);
  headers.set("etag", object.httpEtag);
  headers.set("accept-ranges", "bytes");
  if (!("body" in object)) return new Response(null, { status: 304, headers });
  if (request.method === "HEAD") {
    headers.set("content-length", String(object.size));
    return new Response(null, { headers });
  }
  const range = object.range;
  if (range && request.headers.has("range")) {
    const offset = "offset" in range ? (range.offset ?? 0) : "suffix" in range ? object.size - range.suffix : 0;
    const length = "length" in range ? (range.length ?? object.size - offset) : object.size - offset;
    headers.set("content-range", `bytes ${offset}-${offset + length - 1}/${object.size}`);
    return new Response(object.body, { status: 206, headers });
  }
  return new Response(object.body, { headers });
}

/**
 * Answers /download/<system> (a redirect to the newest package) and /download/<system>.sha256.
 *
 * @example
 * serveDownload(env, url, "mac"); // 302 to /releases/0.1.0/Warren-0.1.0-mac-arm64.zip
 */
async function serveDownload(env: Env, url: URL, name: string): Promise<Response> {
  const wantsHash = name.endsWith(".sha256");
  const system = wantsHash ? name.slice(0, -".sha256".length) : name;
  if (!isSystem(system)) return new Response("Not found\n", { status: 404 });
  const entry = (await readLatest(env))?.[system];
  if (!entry) return new Response(`No Warren package for ${system} yet.\n`, { status: 404 });
  if (wantsHash) {
    return new Response(`${entry.sha256}\n`, {
      headers: { "content-type": "text/plain; charset=utf-8", "cache-control": "no-store" },
    });
  }
  const target = new URL(`/releases/${entry.version}/${entry.file}`, url);
  return new Response(null, { status: 302, headers: { location: target.href, "cache-control": "no-store" } });
}

export default {
  async fetch(request, env): Promise<Response> {
    const url = new URL(request.url);
    const path = url.pathname;

    // The script shows as text in a browser too, so people can read it before they run it.
    if (path === "/install.sh" || (path === "/" && isTerminal(request))) {
      const script = await env.ASSETS.fetch(new Request(new URL("/install.sh", url)));
      return new Response(script.body, {
        status: script.status,
        headers: { "content-type": "text/plain; charset=utf-8", "cache-control": "no-cache" },
      });
    }
    if (path === "/latest.json") return serveObject(env, request, "latest.json");
    if (path.startsWith("/download/")) return serveDownload(env, url, path.slice("/download/".length));
    if (path.startsWith("/releases/") || path.startsWith("/sources/")) {
      return serveObject(env, request, decodeURIComponent(path.slice(1)));
    }
    return env.ASSETS.fetch(request);
  },
} satisfies ExportedHandler<Env>;
