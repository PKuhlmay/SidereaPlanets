// Play in the frame bar (PLANETS-42): how long one run over all frames takes and how long each frame stays.

/** Frames per second when the recording has no time of its own (still frames). */
export const DEFAULT_PLAY_FPS = 25;

/** The shortest duration the field takes, in seconds. */
export const MIN_PLAY_DURATION = 0.1;

/** The duration a recording starts with: its real length, else its frames at 25 per second. */
export function startDuration(duration: number | null, frameCount: number): number {
  const real = duration !== null && Number.isFinite(duration) && duration > 0 ? duration : frameCount / DEFAULT_PLAY_FPS;
  return Math.max(MIN_PLAY_DURATION, Math.round(real * 10) / 10);
}

/** How long each frame stays, in milliseconds: the duration shared by all frames. */
export function frameWait(duration: number, frameCount: number): number {
  return (Math.max(duration, MIN_PLAY_DURATION) * 1000) / Math.max(frameCount, 1);
}
