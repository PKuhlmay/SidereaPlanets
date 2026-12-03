import { describe, expect, it } from "vitest";
import { archLabel, detectPlatform, downloadEntries, formatSize } from "../../../site/assets/platform.js";

const MAC_UA = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Safari/605.1.15";
const WIN_UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";
const LINUX_UA = "Mozilla/5.0 (X11; Linux x86_64; rv:125.0) Gecko/20100101 Firefox/125.0";
const CROS_UA = "Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";
const ANDROID_UA = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Mobile Safari/537.36";
const IPHONE_UA = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Mobile/15E148 Safari/604.1";
const FREEBSD_UA = "Mozilla/5.0 (X11; FreeBSD amd64; rv:125.0) Gecko/20100101 Firefox/125.0";

describe("detectPlatform", () => {
  it("recognizes macOS", () => {
    expect(detectPlatform({ userAgent: MAC_UA, platform: "MacIntel", maxTouchPoints: 0 })).toBe("mac");
    // Client hints name the platform "macOS", which starts with "mac" too.
    expect(detectPlatform({ userAgent: MAC_UA, platform: "macOS", maxTouchPoints: 0 })).toBe("mac");
  });

  it("recognizes Windows", () => {
    expect(detectPlatform({ userAgent: WIN_UA, platform: "Win32", maxTouchPoints: 0 })).toBe("windows");
    expect(detectPlatform({ userAgent: WIN_UA, platform: "", maxTouchPoints: 0 })).toBe("windows");
  });

  it("recognizes Linux", () => {
    expect(detectPlatform({ userAgent: LINUX_UA, platform: "Linux x86_64", maxTouchPoints: 0 })).toBe("linux");
    expect(detectPlatform({ userAgent: LINUX_UA, platform: "", maxTouchPoints: 0 })).toBe("linux");
  });

  it("counts ChromeOS as Linux", () => {
    expect(detectPlatform({ userAgent: CROS_UA, platform: "", maxTouchPoints: 0 })).toBe("linux");
  });

  it("treats an iPad that poses as a Mac as mobile, but a Mac with a trackpad as a Mac", () => {
    expect(detectPlatform({ userAgent: MAC_UA, platform: "MacIntel", maxTouchPoints: 5 })).toBe("mobile");
    expect(detectPlatform({ userAgent: MAC_UA, platform: "MacIntel", maxTouchPoints: 1 })).toBe("mac");
  });

  it("treats Android and iPhone as mobile, even though Android says Linux", () => {
    expect(detectPlatform({ userAgent: ANDROID_UA, platform: "Linux armv81", maxTouchPoints: 5 })).toBe("mobile");
    expect(detectPlatform({ userAgent: IPHONE_UA, platform: "iPhone", maxTouchPoints: 5 })).toBe("mobile");
  });

  it("answers unknown for a system without a download", () => {
    expect(detectPlatform({ userAgent: FREEBSD_UA, platform: "FreeBSD amd64", maxTouchPoints: 0 })).toBe("unknown");
    expect(detectPlatform({ userAgent: "", platform: "", maxTouchPoints: 0 })).toBe("unknown");
  });
});

describe("archLabel", () => {
  it("names the architecture from the file name", () => {
    expect(archLabel("Siderea.Planets_1.1.0_universal.dmg")).toBe("universal");
    expect(archLabel("Siderea.Planets_1.1.0_aarch64.dmg")).toBe("ARM64");
    expect(archLabel("Siderea.Planets_1.1.0_arm64.AppImage")).toBe("ARM64");
    expect(archLabel("Siderea.Planets_1.1.0_x64-setup.exe")).toBe("64-bit Intel/AMD");
    expect(archLabel("Siderea.Planets_1.1.0_amd64.deb")).toBe("64-bit Intel/AMD");
    expect(archLabel("Siderea.Planets_1.1.0_x86_64.AppImage")).toBe("64-bit Intel/AMD");
  });

  it("is empty when the name says nothing", () => {
    expect(archLabel("Siderea.Planets_1.1.0.dmg")).toBe("");
  });
});

describe("formatSize", () => {
  it("shows one decimal below 10 MB and whole megabytes from 10 MB", () => {
    expect(formatSize(5242880)).toBe("5.0 MB");
    expect(formatSize(1572864)).toBe("1.5 MB");
    expect(formatSize(10485760)).toBe("10 MB");
    expect(formatSize(15728640)).toBe("15 MB");
    expect(formatSize(16252928)).toBe("16 MB");
    // 10,200,000 bytes are 9.7 MiB: the limit is mebibytes (1048576 bytes), not megabytes of 1,000,000.
    expect(formatSize(10200000)).toBe("9.7 MB");
    expect(formatSize(10600000)).toBe("10 MB");
    // 10,433,332 bytes are 9.9500 MiB: one decimal rounds up to 10.0, which is shown as "10 MB", never "10.0 MB".
    expect(formatSize(10433332)).toBe("10 MB");
    // Just below that, one decimal still rounds down.
    expect(formatSize(10433331)).toBe("9.9 MB");
  });

  it("is empty without a size", () => {
    expect(formatSize(0)).toBe("");
    expect(formatSize(-1)).toBe("");
  });
});

describe("downloadEntries", () => {
  // Hand-written like the assets list of the GitHub releases API.
  const assets = [
    { name: "Siderea.Planets_1.1.0_aarch64.dmg", size: 31457280, browser_download_url: "https://example.org/arm.dmg" },
    { name: "Siderea.Planets_1.1.0_x64.dmg", size: 5242880, browser_download_url: "https://example.org/intel.dmg" },
    { name: "Siderea.Planets_1.1.0_x64-setup.exe", size: 20971520, browser_download_url: "https://example.org/setup.exe" },
    { name: "Siderea.Planets_1.1.0_amd64.AppImage", browser_download_url: "https://example.org/app.AppImage" },
    { name: "latest.json", size: 900, browser_download_url: "https://example.org/latest.json" },
  ];

  it("lists every matching asset and names the architecture when several compete", () => {
    expect(downloadEntries(assets, "dmg")).toEqual([
      { href: "https://example.org/arm.dmg", label: "Download the .dmg (ARM64)", file: "Siderea.Planets_1.1.0_aarch64.dmg · 30 MB" },
      { href: "https://example.org/intel.dmg", label: "Download the .dmg (64-bit Intel/AMD)", file: "Siderea.Planets_1.1.0_x64.dmg · 5.0 MB" },
    ]);
  });

  it("leaves the architecture out when only one asset matches", () => {
    expect(downloadEntries(assets, "exe")).toEqual([
      { href: "https://example.org/setup.exe", label: "Download the installer", file: "Siderea.Planets_1.1.0_x64-setup.exe · 20 MB" },
    ]);
  });

  it("matches the file ending without regard to case and leaves out the size when there is none", () => {
    expect(downloadEntries(assets, "appimage")).toEqual([
      { href: "https://example.org/app.AppImage", label: "Download the AppImage", file: "Siderea.Planets_1.1.0_amd64.AppImage" },
    ]);
  });

  it("is empty without a matching asset, so the fallback link stays", () => {
    expect(downloadEntries(assets, "deb")).toEqual([]);
    expect(downloadEntries([], "dmg")).toEqual([]);
  });

  it("does not match a file that only contains the ending", () => {
    const tricky = [{ name: "notes.dmg.txt", size: 10, browser_download_url: "https://example.org/notes" }];
    expect(downloadEntries(tricky, "dmg")).toEqual([]);
  });

  // The asset names of the real release v1.1.0 (gh release view v1.1.0), as release.yml names them. Updater files, signatures
  // and the checksums must not turn into buttons: one clean button per kind, and the portable ZIP gets a kind of its own.
  describe("with the assets of a real release", () => {
    const names = [
      "latest.json",
      "SHA256SUMS.txt",
      "Siderea-Planets_1.1.0_Linux-x64.AppImage",
      "Siderea-Planets_1.1.0_Linux-x64.AppImage.sig",
      "Siderea-Planets_1.1.0_Linux-x64.deb",
      "Siderea-Planets_1.1.0_Linux-x64.deb.sig",
      "Siderea-Planets_1.1.0_macOS-universal.app.tar.gz",
      "Siderea-Planets_1.1.0_macOS-universal.app.tar.gz.sig",
      "Siderea-Planets_1.1.0_macOS-universal.dmg",
      "Siderea-Planets_1.1.0_Windows-x64-portable.zip",
      "Siderea-Planets_1.1.0_Windows-x64-setup.exe",
      "Siderea-Planets_1.1.0_Windows-x64-setup.exe.sig",
    ];
    const release = names.map((name) => ({ name, browser_download_url: `https://example.org/${name}` }));

    it("gives exactly one button per kind, without an architecture", () => {
      expect(downloadEntries(release, "dmg")).toEqual([
        { href: "https://example.org/Siderea-Planets_1.1.0_macOS-universal.dmg", label: "Download the .dmg", file: "Siderea-Planets_1.1.0_macOS-universal.dmg" },
      ]);
      expect(downloadEntries(release, "exe")).toEqual([
        { href: "https://example.org/Siderea-Planets_1.1.0_Windows-x64-setup.exe", label: "Download the installer", file: "Siderea-Planets_1.1.0_Windows-x64-setup.exe" },
      ]);
      expect(downloadEntries(release, "appimage")).toEqual([
        { href: "https://example.org/Siderea-Planets_1.1.0_Linux-x64.AppImage", label: "Download the AppImage", file: "Siderea-Planets_1.1.0_Linux-x64.AppImage" },
      ]);
      expect(downloadEntries(release, "deb")).toEqual([
        { href: "https://example.org/Siderea-Planets_1.1.0_Linux-x64.deb", label: "Download the .deb", file: "Siderea-Planets_1.1.0_Linux-x64.deb" },
      ]);
    });

    it("gives exactly the portable ZIP for the portable kind", () => {
      expect(downloadEntries(release, "portable")).toEqual([
        { href: "https://example.org/Siderea-Planets_1.1.0_Windows-x64-portable.zip", label: "Download the portable ZIP", file: "Siderea-Planets_1.1.0_Windows-x64-portable.zip" },
      ]);
    });

    it("does not take any other .zip for the portable kind", () => {
      const other = [{ name: "source.zip", browser_download_url: "https://example.org/source.zip" }];
      expect(downloadEntries(other, "portable")).toEqual([]);
    });

    it("reads the architecture from the release names", () => {
      expect(archLabel("Siderea-Planets_1.1.0_macOS-universal.dmg")).toBe("universal");
      expect(archLabel("Siderea-Planets_1.1.0_Windows-x64-setup.exe")).toBe("64-bit Intel/AMD");
      expect(archLabel("Siderea-Planets_1.1.0_Linux-x64.AppImage")).toBe("64-bit Intel/AMD");
    });
  });
});
