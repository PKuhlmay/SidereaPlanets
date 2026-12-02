// The pure logic of the download section, apart from site.js so that the tests can import it (site/assets/platform.d.ts types it).
// It is a static browser module: no DOM, no network, no build step.

/**
 * The system of a visitor as the download section knows it.
 * `platform` is navigator.userAgentData.platform or navigator.platform, whichever exists.
 * @param {{ userAgent: string, platform: string, maxTouchPoints: number }} env
 * @returns {"mobile" | "mac" | "windows" | "linux" | "unknown"}
 */
export function detectPlatform(env) {
  var ua = env.userAgent.toLowerCase();
  var platform = env.platform.toLowerCase();
  if (/android|iphone|ipad|ipod/.test(ua)) return "mobile";
  if (platform.indexOf("mac") === 0 || ua.indexOf("macintosh") >= 0) {
    // iPadOS pretends to be a Mac but has a touch screen.
    return env.maxTouchPoints > 1 ? "mobile" : "mac";
  }
  if (platform.indexOf("win") === 0 || ua.indexOf("windows") >= 0) return "windows";
  if (platform.indexOf("linux") >= 0 || ua.indexOf("linux") >= 0 || ua.indexOf("cros") >= 0) return "linux";
  return "unknown";
}

export var PLATFORM_NAMES = { mac: "macOS", windows: "Windows", linux: "Linux" };

export var KIND_PATTERNS = {
  dmg: /\.dmg$/i,
  exe: /\.exe$/i,
  appimage: /\.appimage$/i,
  deb: /\.deb$/i,
  portable: /-portable\.zip$/i,
};
export var KIND_LABELS = { dmg: "the .dmg", exe: "the installer", appimage: "the AppImage", deb: "the .deb", portable: "the portable ZIP" };

/** @param {string} name */
export function archLabel(name) {
  if (/universal/i.test(name)) return "universal";
  if (/aarch64|arm64/i.test(name)) return "ARM64";
  if (/x64|amd64|x86_64/i.test(name)) return "64-bit Intel/AMD";
  return "";
}

/** @param {number} bytes */
export function formatSize(bytes) {
  if (!(bytes > 0)) return "";
  // Round to one decimal first: 9.96 MB would print "10.0 MB", so the limit of 10 MB is checked on the rounded value.
  var mebibytes = Math.round((bytes / 1048576) * 10) / 10;
  return (mebibytes >= 10 ? Math.round(mebibytes) : mebibytes.toFixed(1)) + " MB";
}

/**
 * The buttons of one kind of download, one per matching asset of the release. An empty list means there is no such asset, and the
 * fallback link to the releases page stays. The architecture is only named when several assets compete.
 * @param {{ name: string, size?: number, browser_download_url: string }[]} assets
 * @param {"dmg" | "exe" | "appimage" | "deb" | "portable"} kind
 * @returns {{ href: string, label: string, file: string }[]}
 */
export function downloadEntries(assets, kind) {
  var matches = assets.filter(function (asset) {
    return KIND_PATTERNS[kind].test(asset.name);
  });
  return matches.map(function (asset) {
    var arch = matches.length > 1 ? archLabel(asset.name) : "";
    return {
      href: asset.browser_download_url,
      label: "Download " + KIND_LABELS[kind] + (arch ? " (" + arch + ")" : ""),
      file: asset.name + (asset.size ? " · " + formatSize(asset.size) : ""),
    };
  });
}
