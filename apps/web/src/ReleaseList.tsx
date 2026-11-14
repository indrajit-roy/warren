import { useQuery } from "@tanstack/react-query";
import type { Release } from "./releases.ts";
import * as styles from "./releases.css.ts";
import { releasesQuery } from "./releases.ts";
import { button, pageHead, spacer, surface } from "./ui.css.ts";

const dateFormat = new Intl.DateTimeFormat(undefined, { dateStyle: "medium" });

/**
 * Turns a release into the text to show.
 *
 * @example
 * describeRelease({ id: 1, name: "", tag_name: "v2.0.0", published_at: null })
 * // { title: "v2.0.0", published: "Not published" }
 */
function describeRelease(release: Release): { title: string; published: string } {
  return {
    title: release.name || release.tag_name,
    published: release.published_at
      ? dateFormat.format(new Date(release.published_at))
      : "Not published",
  };
}

/** Shows the latest Tauri releases, with loading, error and refresh states. */
export function ReleaseList() {
  const { data, error, isPending, isFetching, refetch } = useQuery(releasesQuery);

  return (
    <section className="releases" aria-labelledby="releases-heading">
      <div className={pageHead}>
        <h2 id="releases-heading">Tauri releases</h2>
        <span className={spacer} />
        <button
          type="button"
          className={button.fill}
          onClick={() => void refetch()}
          disabled={isFetching}
        >
          {isFetching ? "Refreshing…" : "Refresh"}
        </button>
      </div>

      {isPending && <p role="status">Loading releases…</p>}
      {error && <p role="alert">Could not load releases: {error.message}</p>}
      {data && data.length === 0 && <p>No releases found.</p>}
      {data && data.length > 0 && (
        <ul className={`${surface} ${styles.list} release-list`}>
          {data.map((release) => {
            const { title, published } = describeRelease(release);
            return (
              <li key={release.id} className={styles.item}>
                <span className={styles.title}>{title}</span>
                <code className={styles.meta}>{release.tag_name}</code>
                <span className={styles.meta}>{published}</span>
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}
