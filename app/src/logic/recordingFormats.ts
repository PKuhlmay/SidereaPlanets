// The files a recording can come from: the filters of the "Select Recording…" dialog, and from them the endings the Mac
// registers for Open With and for a drop on the Dock icon (`bundle.fileAssociations` in src-tauri/tauri.macos.conf.json).

import { t, type MessageKey } from "../i18n";

export interface FileFilter {
  name: string;
  extensions: string[];
}

// Order of the "Open file(s)" dialog (docs/formats.md); the names are looked up when the dialog opens, in the language of the window.
const formats: { nameKey: MessageKey; extensions: string[] }[] = [
  { nameKey: "recording.filter.video", extensions: ["avi", "ser"] },
  { nameKey: "recording.filter.still", extensions: ["bmp", "jpg", "jpeg", "tif", "tiff", "png"] },
  { nameKey: "recording.filter.fits", extensions: ["fit", "fits", "fts"] },
];

/** Filters and order of the "Open file(s)" dialog (docs/formats.md), named in the current language. */
export const recordingFilters = (): FileFilter[] => formats.map((format) => ({ name: t(format.nameKey), extensions: format.extensions }));

/** Every ending of a recording, without the dot. */
export const recordingExtensions: string[] = formats.flatMap((format) => format.extensions);
