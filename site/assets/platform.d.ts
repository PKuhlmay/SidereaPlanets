// Types of platform.js for the tests; the browser does not load this file.
export type DownloadKind = "dmg" | "exe" | "appimage" | "deb" | "portable";
export type DetectedPlatform = "mobile" | "mac" | "windows" | "linux" | "unknown";

export interface PlatformEnv {
  userAgent: string;
  platform: string;
  maxTouchPoints: number;
}
export interface ReleaseAsset {
  name: string;
  size?: number;
  browser_download_url: string;
}
export interface DownloadEntry {
  href: string;
  label: string;
  file: string;
}

export function detectPlatform(env: PlatformEnv): DetectedPlatform;
export const PLATFORM_NAMES: Record<string, string>;
export const KIND_PATTERNS: Record<DownloadKind, RegExp>;
export const KIND_LABELS: Record<DownloadKind, string>;
export function archLabel(name: string): string;
export function formatSize(bytes: number): string;
export function downloadEntries(assets: ReleaseAsset[], kind: DownloadKind): DownloadEntry[];
