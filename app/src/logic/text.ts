// Texts with a number in them.

/** "1 frame", "10 frames". */
export function framesText(count: number): string {
  return `${count} ${count === 1 ? "frame" : "frames"}`;
}

/** The status bar after Save Aligned Video and Save Averaged Video. */
export function savedVideoText(name: string, frames: number): string {
  return `Saved ${name} (${framesText(frames)})`;
}
