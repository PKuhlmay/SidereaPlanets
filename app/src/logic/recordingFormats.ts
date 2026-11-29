// The files a recording can come from: the filters of the "Select Recording…" dialog, and from them the endings the Mac
// registers for Open With and for a drop on the Dock icon (`bundle.fileAssociations` in src-tauri/tauri.macos.conf.json).

export interface FileFilter {
  name: string;
  extensions: string[];
}

/** Filters and order of the "Open file(s)" dialog (docs/formats.md). */
export const recordingFilters: FileFilter[] = [
  { name: "Video (*.avi *.ser)", extensions: ["avi", "ser"] },
  { name: "Still frames (*.bmp *.jpg *.tif *.png)", extensions: ["bmp", "jpg", "jpeg", "tif", "tiff", "png"] },
  { name: "FITS frames (*.fit *.fits *.fts)", extensions: ["fit", "fits", "fts"] },
];

/** Every ending of a recording, without the dot. */
export const recordingExtensions: string[] = recordingFilters.flatMap((filter) => filter.extensions);
