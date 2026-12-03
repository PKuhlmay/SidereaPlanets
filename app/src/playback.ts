// Play in the frame bar (PLANETS-42): shows the frames one after the other as a film over the duration the field names.
//
// One request at a time, one frame ahead: the next frame is read while the current one is on screen, and the one after it is asked for
// only when that one has arrived, so requests never pile up. A frame that arrives later than its time is not skipped; playing runs as
// fast as the frames load and does not hurry to catch up.
// Every other way to change the frame (slider, arrows, Go to frame), a change of step and a new recording stop it.

import { reactive, watch } from "vue";
import { startDuration, frameWait } from "./logic/playback";
import { readFrameAhead, showFrame, showFrameRead } from "./recording";
import { session } from "./state";

export const playback = reactive({
  playing: false,
  /** Seconds one run over all frames takes; set from the recording whenever one opens. */
  duration: 0,
  /** How many times faster than the duration says (1, 2, 5 or 10); stays when another recording opens. */
  speed: 1,
});

// Each run has its own number; a run whose number is no longer current ends at its next look.
let run = 0;
// The frame playback asked for last: any other change of `session.frame` came from the user.
let expected = -1;

export function stopPlayback(): void {
  run++;
  playback.playing = false;
}

/** Shows `index` on behalf of playback. */
function show(index: number): Promise<boolean> {
  expected = index;
  return showFrame(index);
}

const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

/** Plays from the frame shown; from the first frame when the last one is shown. Stops at the last frame. */
export async function startPlayback(): Promise<void> {
  const count = session.info?.frameCount ?? 0;
  if (playback.playing || count < 2) return;
  const token = ++run;
  const last = count - 1;
  playback.playing = true;
  if (session.frame >= last) {
    const ok = await show(0);
    if (token !== run) return;
    if (!ok) return stopPlayback();
  }
  let due = performance.now();
  // The frame after the one on screen, already on its way.
  let ahead = readFrameAhead(session.frame + 1);
  for (;;) {
    due += frameWait(playback.duration, count, playback.speed);
    const now = performance.now();
    // Late: no burst to catch up, the next frame is due when this one is shown.
    if (due < now) due = now;
    await sleep(due - now);
    const image = await ahead;
    if (token !== run) return;
    if (!image) return stopPlayback();
    const next = session.frame + 1;
    expected = next;
    showFrameRead(next, image);
    if (next >= last) return stopPlayback();
    ahead = readFrameAhead(next + 1);
  }
}

export function togglePlayback(): void {
  if (playback.playing) stopPlayback();
  else void startPlayback();
}

// A frame other than the one playback asked for: the user took over.
watch(
  () => session.frame,
  (frame) => {
    if (playback.playing && frame !== expected) stopPlayback();
  },
  { flush: "sync" },
);
// Another step or another recording (or none): the film ends, and a new recording starts with its own duration.
watch(() => session.view, stopPlayback, { flush: "sync" });
watch(
  () => session.info,
  (info) => {
    stopPlayback();
    playback.duration = info ? startDuration(info.duration, info.frameCount) : 0;
  },
  { flush: "sync" },
);
