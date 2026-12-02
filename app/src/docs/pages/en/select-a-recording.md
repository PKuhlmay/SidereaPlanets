---
title: Select a recording
group: Getting started
order: 2
---
# Select a recording

Press **Select Recording** in the step *Open* (or in the toolbar) and pick a recording. You can also drop a video or a series of images onto the window, or press **⌘O** (Windows and Linux: **Ctrl+O**). On the Mac you can also drop the files on the Dock icon or choose **Open With ▸ Siderea Planets** in Finder. Siderea Planets reads it frame by frame, so even long videos with thousands of frames do not have to fit into memory.

## Supported files

| Format | Extensions | What works |
|---|---|---|
| SER | .ser | 8 to 16 bit, mono and color |
| AVI video | .avi | Uncompressed, Lagarith, MJPEG, HuffYUV |
| Still frames | .bmp .jpg .jpeg .tif .tiff .png | One image, or several images as one series |
| FITS frames | .fit .fits .fts | One image, or several images as one series |

> Your recording is only read, never changed.

## Step by step

1. Press **Select Recording** at the bottom of the step panel, or at the top left of the toolbar. Both do the same. The panel also lists the files you opened last under *Recent Recordings*; a click opens one of them.
2. Choose a .ser or .avi file, or one or more images. The file type list in the dialog offers *Video (\*.avi \*.ser)*, *Still frames (\*.bmp \*.jpg \*.tif \*.png)*, *FITS frames (\*.fit \*.fits \*.fts)* and *All files*. To open a series of images, select all of its files at once in the dialog, or drop them on the window.
3. The recording opens and the step *Alignpoints* follows. Name, size, number of frames and codec appear at the right of the step bar, for example `1024×680 · 10 frames · DIB`. The step *Open* then lists the file in detail: format, codec, size, bit depth, number of frames, color and frame rate, and observer, instrument and telescope where the file has them.

Two optional helper pictures, a **darkframe** and a **flatfield**, can be loaded in the step *Open* once the recording is open; see [Darkframe, flatfield and reference image](calibration).

To open another recording later, click the step *Open* again, or press **Select Recording** in the toolbar. A new recording starts the work over; if the stack or the sharpened image has not been saved, you are asked first (see [Save and export](save-and-export)). **Clear Recent** under the list of *Recent Recordings* empties it. When you are done with a recording, the step *Open* offers **Select Another Recording…**. To start over with an empty window instead, choose **File ▸ New Project** (**⌘N**, Windows and Linux: **Ctrl+N**): the recording and all results are closed, while your settings and *Recent Recordings* stay. If the stack or the sharpened image has not been saved, you are asked first.

## Series of images

Several image files open as **one recording with one frame per file**, for example the frames a camera saved as single PNG or TIFF files. The files are ordered by name with numbers counted by their value, so `frame2` comes before `frame10`. The name shown in the window title and in the step bar is the first file in that order, whichever file you picked first. PNG, TIFF, BMP, JPEG and FITS files can be mixed, as long as every image has the same size and the same color layout (mono or color) as the first one; otherwise the frame that does not fit is refused with a message. A video file cannot be mixed with images. Alpha channels are ignored, and images deeper than 8 bit are kept at up to 16 bit.

More details on the files are on the page [Supported formats](supported-formats).

## Several videos

Several SER or AVI files, selected together in the dialog or dropped on the window, open as **one recording**: the frames of the first video, then those of the second, and so on, in natural order by name as with images. That way the captures of one night are stacked together. The step *Open* lists the videos under *Files* in the order they play, each with its number of frames, and the name of the recording counts the further videos (`(+2)`); while they open, the status bar says so. All videos must have the same size and the same color as the first one; otherwise none is opened and the message names the file that does not fit. SER and AVI can be mixed, videos and images cannot.

For *De-rotate images* the pauses between the videos count. SER files whose frames all carry a time use those times. Otherwise each video starts when its file was last saved minus its length; if those dates are missing or overlap (a copy can give every file the same date), the videos count as recorded back to back.
