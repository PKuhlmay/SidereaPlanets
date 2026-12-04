---
title: Alignpoints, Align and Best Frames
group: Using the window
order: 5
---
# Alignpoints, Align and Best Frames

Steps 2 to 4: find the planet in every frame, measure how far each frame has to move and keep the sharpest ones. This page names the parts of the three steps; how they work is in [Align your frames](align-your-frames) and [Frame quality and Best Frames](frame-quality-and-limit).

## The three steps

| Step | Button | What it does | Then |
|---|---|---|---|
| 2 Alignpoints | Set Alignpoints | Places alignpoints on the frame that is shown | Align |
| 3 Align | Align | Lines up all frames on them and rates how sharp each frame is | Best Frames |
| 4 Best Frames | Keep Best Frames | Keeps the sharpest frames | Stack |

The steps follow each other in this order: **Align** is possible after **Set Alignpoints**, **Keep Best Frames** after Align. Each button runs its step and the next step opens by itself. A step that is done carries a check mark; click it to see its result again. After a run the panel shows the result in one line: *82 points* for Alignpoints, *10 frames rated* for Align, *8 of 10 frames kept* for Best Frames. **Set Alignpoints**, **Align** and **Keep Best Frames** stay available once they have run, also after Stack and Wavelets; the panel then offers **Set Alignpoints Again**, **Align Again** or **Keep Best Frames Again**. Running one again discards what was built on the old result: for Set Alignpoints and Align the choice of frames, the stack, the sharpened image and the color adjustment, for Keep Best Frames the stack. See [Align your frames](align-your-frames).

## Settings in the step panel

| Step | Settings you see first | Under Advanced |
|---|---|---|
| Alignpoints | The **Threshold** slider (*more points* to *fewer points*, afterwards *Threshold · 82 points* or similar), Min. distance between points (px), Min. distance from image edge (px), **Draw Region** | The group *Point Placement*: Brightness measure with Min. brightness (0–255) and Max. brightness (0–255), Number of alignpoints, Keep points inside the scan frame, and the group *Reference Image* with **Load…** and **Remove** (see [Darkframe, flatfield and reference image](calibration)). See [Align your frames](align-your-frames) |
| Align | Box size per point (px), Max. point shift (px) | *Alignment mode* with **No Align** and **Scan Frames**, and the rest of the alignment settings: Show Alignment, Align by center of gravity, Brightness threshold, Estimate rotation |
| Best Frames | The four modes At least % of the best quality, Best % of frames, Best frames per point and Best number of frames, each with its field, and the quality chart. See [Frame quality and Best Frames](frame-quality-and-limit) | Nothing |

**Draw Region**, **Scan Frames**, *Keep points inside the scan frame*, *Align by center of gravity* with its *Brightness threshold* and *Estimate rotation* are explained in [Align your frames](align-your-frames). **No Align** is dimmed and marked **Not available yet**, and so is *Show Alignment*.

## Quality chart

The Best Frames step shows the quality of the frames as bars, one bar per frame, the sharpest frame on the left and the blurriest on the right. Kept frames are orange, dropped ones gray. A dashed line marks the limit: for At least % of the best quality a horizontal line at that quality, for the other modes a vertical line after the last frame that stays. With more frames than pixels, one bar stands for several frames. The chart follows every change of the value at once.

## Check boxes in the Show menu

In these three steps **Show ▾** at the top right of the image holds: Show Full Image · Show Region · Show Alignpoints (on) · Show Align Data · Show Frame List · Show Quality Graph · Show Prefilter. **Show Region** is locked until a region is drawn. **Show Full Image**, **Show Align Data** and **Show Prefilter** are **Not available yet**: they sit under a heading of that name in the menu and cannot be chosen. The others are described in [The image area](image-area).

## Frame bar

At the bottom: the state (*Loaded*, after Align *Aligned*), **Go to frame**, the arrows for the previous and the next frame, a slider over all frames and the position, for example `Frame 5 of 10`. Moving the slider shows that frame in the image. The arrows are locked at the first and the last frame. On the keyboard the left and right arrow keys do the same, as long as no field has the focus; **⌘[** and **⌘]** (Windows and Linux: **Ctrl+[** and **Ctrl+]**) do it even in a field; on the Mac **⌥⌘←** and **⌥⌘→** (menu **View ▸ Previous Frame** and **Next Frame**) do too. The frame bar is there in Alignpoints, Align and Best Frames only. In the step Alignpoints it is hidden while a reference image is loaded, because the image area then shows that image and not a frame.

**Play** next to the arrows shows the frames one after the other, as a film; it turns into **Pause** while it plays. **Duration (s)** sets how long one run over all frames takes, so each frame stays for the duration divided by the number of frames. The field starts at the real length of the recording: for an AVI the number of frames divided by its frame rate, for a SER file the time from its first to its last frame, for several videos the lengths added up (the pauses between them do not count). Still frames have no time of their own and start at 25 frames per second. The speed menu next to the slider plays 2×, 5× or 10× faster than the duration says (1× is the duration itself); it can be changed while the film plays and stays when you open another recording. You can change the duration while the film plays. Play starts at the frame shown and stops at the last frame; Play at the last frame starts again at frame 1. **Pause** stops at the frame shown, and Play goes on from there. Moving the slider, the arrows, **Go to frame**, a click on another step or opening another recording stops the film. The **Space** bar does the same as Play and Pause, as long as no field or button has the focus. A frame is never skipped: if the frames cannot be loaded as fast as the duration asks, the film runs as fast as they load and is slower than the duration says.

## Frame List and Quality Graph

**Show Frame List** lists every frame with a check mark; after Align the best frame comes first, with its quality in percent of the best frame and, with **Estimate rotation**, the angle of the frame in degrees. **Check All** and **Check None** work, **Clear List** is **Not available yet**. **Go to Best Frame** in the card (and under the quality chart in the step Best Frames) shows the best frame and opens the step Alignpoints, so that you can line all frames up on it; it is grayed out until Align has run. See [Frame quality and Best Frames](frame-quality-and-limit). **Show Quality Graph** draws Quality and Difference per frame as two lines; before Align it asks you to run Align.

New to a term? See the [Glossary](glossary).
