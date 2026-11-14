import { queryOptions } from "@tanstack/react-query";
import { z } from "zod";

const RELEASES_URL = "https://api.github.com/repos/tauri-apps/tauri/releases?per_page=8";

const releaseSchema = z.object({
  id: z.number(),
  name: z.string().nullable(),
  tag_name: z.string(),
  published_at: z.string().nullable(),
});
export type Release = z.infer<typeof releaseSchema>;

/**
 * Fetches the latest Tauri releases from GitHub and validates the response.
 *
 * @example
 * const releases = await fetchReleases(); // [{ id, name, tag_name, published_at }, ...]
 */
export async function fetchReleases(): Promise<Release[]> {
  const response = await fetch(RELEASES_URL, {
    headers: { Accept: "application/vnd.github+json" },
  });
  if (!response.ok) {
    throw new Error(`GitHub answered ${response.status} ${response.statusText}`);
  }
  const body: unknown = await response.json();
  return z.array(releaseSchema).parse(body);
}

/** Query options for the releases list, for use with `useQuery`. */
export const releasesQuery = queryOptions({
  queryKey: ["tauri-releases"],
  queryFn: fetchReleases,
});
