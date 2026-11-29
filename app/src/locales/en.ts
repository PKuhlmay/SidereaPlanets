// The English messages: the source language, and the one that gives the keys their type. One JSON file per area (the file name is
// the first part of every key in it, e.g. `stack.json` holds `stack.*`). The other languages sit in `./<language>/` with the same files.

import about from "./en/about.json";
import align from "./en/align.json";
import alignpoints from "./en/alignpoints.json";
import app from "./en/app.json";
import calibration from "./en/calibration.json";
import cards from "./en/cards.json";
import colour from "./en/colour.json";
import common from "./en/common.json";
import crop from "./en/crop.json";
import derotation from "./en/derotation.json";
import discard from "./en/discard.json";
import docs from "./en/docs.json";
import frames from "./en/frames.json";
import geometry from "./en/geometry.json";
import histogram from "./en/histogram.json";
import jobs from "./en/jobs.json";
import limit from "./en/limit.json";
import menu from "./en/menu.json";
import open from "./en/open.json";
import recording from "./en/recording.json";
import save from "./en/save.json";
import settings from "./en/settings.json";
import shell from "./en/shell.json";
import stack from "./en/stack.json";
import statusbar from "./en/statusbar.json";
import steps from "./en/steps.json";
import toolbar from "./en/toolbar.json";
import update from "./en/update.json";
import viewer from "./en/viewer.json";
import wavelets from "./en/wavelets.json";

/** The areas, which are the names of the files in every language folder. */
export const AREAS = [
  "about", "align", "alignpoints", "app", "calibration", "cards", "colour", "common", "crop", "derotation", "discard", "docs", "frames",
  "geometry", "histogram", "jobs", "limit", "menu", "open", "recording", "save", "settings", "shell", "stack", "statusbar", "steps",
  "toolbar", "update", "viewer", "wavelets",
] as const;

export default {
  ...about, ...align, ...alignpoints, ...app, ...calibration, ...cards, ...colour, ...common, ...crop, ...derotation, ...discard,
  ...docs, ...frames, ...geometry, ...histogram, ...jobs, ...limit, ...menu, ...open, ...recording, ...save, ...settings, ...shell,
  ...stack, ...statusbar, ...steps, ...toolbar, ...update, ...viewer, ...wavelets,
};
