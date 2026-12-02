// The settings that are kept in localStorage (recent recordings, preview area, usage readout, theme, update setting) are global: the
// web views of all windows of the app share one storage, and the `storage` event tells a window what another one wrote. A window that
// opens later reads the values when it starts, so only the changes made while it is open need this (PLANETS-33).

/** Runs `handler` when another window changed `key` (or cleared the storage); the handler reads the new value itself. */
export function onStorageChange(key: string, handler: () => void): void {
  if (typeof window === "undefined" || typeof window.addEventListener !== "function") return;
  window.addEventListener("storage", (event) => {
    if (event.key === key || event.key === null) handler();
  });
}
