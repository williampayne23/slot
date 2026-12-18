/**
 * Whether this is the build that stands alone on a web server, with no handheld behind it. Games
 * are then kept in the browser, and the pages that manage a handheld are left out. Set by
 * building with VITE_STANDALONE=1.
 */
export const STANDALONE = import.meta.env.VITE_STANDALONE === '1'

/** Where the page's own files are served from, ending in a slash. */
export const BASE = import.meta.env.BASE_URL
