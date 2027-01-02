// printshop Helper, the Mac app in helper/ that opens a project's own file in Bambu Studio. A page can't ask whether it's
// installed, so the helper tells it: installing opens printshop at #helper=on, and uninstalling at #helper=off.

/** What an address says about the helper, or null if nothing. */
export const heardOfHelper = (hash: string) => (hash === "#helper=on" ? true : hash === "#helper=off" ? false : null);

/** Asks the helper for a file in a project, by its path in the projects folder. */
export const helperLink = (path: string) => `printshop-helper://open?path=${encodeURIComponent(path)}`;

/** Installs the helper on a Mac, pasted into Terminal. */
export const installCommand = (address: string) =>
  `curl -fsSL https://github.com/daviscollins/printshop/releases/latest/download/install-helper.sh | bash -s -- ${address}`;
