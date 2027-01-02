// The Mac app (mac/) opens a project's own file in Bambu Studio, on the Mac that runs printshop and on others. A page can't
// ask whether it's installed, so the app tells it: setting it up opens printshop at #helper=on, and uninstalling at
// #helper=off. "Helper" is what that part of the app is called in the code.

/** What an address says about the helper, or null if nothing. */
export const heardOfHelper = (hash: string) => (hash === "#helper=on" ? true : hash === "#helper=off" ? false : null);

/** Asks the helper for a file in a project, by its path in the projects folder. */
export const helperLink = (path: string) => `printshop-helper://open?path=${encodeURIComponent(path)}`;

/** The Mac app's disk image, of the newest release. */
export const MAC_APP = "https://github.com/daviscollins/printshop/releases/latest/download/printshop.dmg";
