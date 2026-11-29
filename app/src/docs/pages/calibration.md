---
title: Darkframe, flatfield and reference image
group: Using the window
order: 4.5
---
# Darkframe, flatfield and reference image

Three optional extras that make the result cleaner. None of them is needed for a first stack. New to a term? See the [Glossary](glossary).

## Darkframe and flatfield

A camera adds a little to every picture that has nothing to do with the sky: hot pixels and a faint glow of the sensor. And the telescope does not light the picture evenly: the corners are darker, and dust on the sensor casts small shadows. Two helper pictures correct this:

- A **darkframe** is a picture taken with the lens covered, with the same camera settings (exposure, gain, temperature) as the recording. It shows only what the camera adds.
- A **flatfield** is a picture of an evenly lit surface (a white screen or a t-shirt over the front of the telescope) taken with the same optics and the same focus. It shows how the light falls off and where the dust is.

Both are loaded in the step **Open**, in the group **Calibration**, after a recording is open. Press **Load…** in the row of the darkframe or the flatfield and choose the file. It can be:

- one image (BMP, JPEG, TIFF, PNG or FITS), or
- a video (AVI or SER), or several images selected together. Siderea Planets then takes the **average** of all of their frames, which is less noisy than any single picture.

The file must have the size and the color layout of the recording (the same width, the same height, and color or gray like the recording). Otherwise it is refused, and the message names both sizes. **Replace…** loads another file, **Remove** takes it out again. If you open another recording, a darkframe or flatfield stays when it fits the new recording and is dropped when it does not.

### What is done with them

Every frame is corrected at the moment it is read, in this order:

1. The darkframe is subtracted from the frame, pixel by pixel. A pixel cannot get darker than black.
2. The frame is divided by the flatfield. Before that, the flatfield is **normalized**: each color channel is divided by its own average, so that the average of the flatfield becomes 1. The flatfield therefore evens out the light but does not change the overall brightness. Dividing each color by its own average also takes out a color cast of the light you used for the flatfield. Where the flatfield is very dark (a dead pixel, less than a tenth of its average), it is treated as a tenth, so a frame is never blown up there.

The result is limited to the range from black to white. The darkframe is **not** taken off the flatfield: if your flatfield needs its own darkframe, subtract it before and load the finished flatfield.

The corrected frames are what you see in the image area and what all later steps use: Set Alignpoints, Align, Keep Best Frames, Stack and the two videos **Save Aligned Video…** and **Save Averaged Video…**. Your recording file is never changed.

Loading, replacing or removing a darkframe or flatfield changes every frame, so Align, Keep Best Frames, Stack and everything after them are discarded and have to run again. The alignpoints stay.

## Reference image

Normally the frame that is shown when you press **Set Alignpoints** is the reference: the alignpoints are placed on it, and all other frames are lined up on it. A **reference image** replaces that frame by a picture you load. Typical use: a sharper image of the same recording, for example the stack from an earlier run saved with **Save Image** in the Stack step, so that the frames are lined up on a sharp picture and not on one noisy frame.

Load it in the step **Alignpoints**, under **Advanced**, in the group **Reference Image**. The reference image:

- must be one image file (BMP, JPEG, TIFF, PNG or FITS) with exactly the width, the height and the color layout of the recording;
- is used as it is: a darkframe and a flatfield are not applied to it, because it is a finished picture;
- is shown in the image area in the step Alignpoints (and in the Stack step until there is a stack) with the label *Reference image*, instead of a frame; the frame bar is not shown in the step Alignpoints while it is there;
- is where **Set Alignpoints** places the alignpoints, whatever frame was shown;
- is what **Align**, **Stack**, **Save Aligned Video…** and **Save Averaged Video…** line all frames up on. The stack lies where the planet is in the reference image, and **Even out frame brightness** levels the frames to the brightness of the reference image;
- with **De-rotate images** on, counts as taken at the middle of the recording, the time all frames are turned to. The planet is measured on it.

Loading or removing a reference image discards the alignpoints and everything built on them (Align, Keep Best Frames, Stack and the later steps): the points were set on the old reference. Set Alignpoints has to run again.

## Project file

A project remembers the files of the darkframe, the flatfield and the reference image (their paths, not the pictures). When you open the project, Siderea Planets loads them again; a file that has been moved or deleted is named in the status bar and skipped, and the rest of the project opens. See [Save and export](save-and-export).
