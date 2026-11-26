/** The systems that Warren runs on. */
export type System = "mac" | "linux";

/**
 * Guesses the system of the person who opened the page, from the browser. Other systems
 * (Windows, phones) get macOS, the most common system in the team. The person can change it.
 *
 * @example
 * detectSystem(); // "linux" in Firefox on Ubuntu
 */
export function detectSystem(): System {
  const agent = navigator.userAgent;
  if (/Linux|X11/.test(agent) && !/Android/.test(agent)) return "linux";
  return "mac";
}
