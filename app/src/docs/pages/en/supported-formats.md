---
title: Supported formats
group: Reference
order: 10
---
# Supported formats

What Siderea Planets can read today. Anything that is planned but does not work yet is marked **Not available yet**.

## SER

Raw video from astronomy cameras. Bit depths from 8 to 16 bit, mono as well as RGB and BGR color. Bayer data is kept as raw data together with its pattern. Recordings made with INDI open as well.

## AVI

| Variant | Status |
|---|---|
| Uncompressed (8 bit with palette, 24 and 32 bit), including large files in several segments | Works |
| Lagarith | Works |
| MJPEG | Works |
| HuffYUV | Works |
| MPEG (.mpg, .mpeg) | Not available yet |

Several SER or AVI files opened together play one after the other as one recording, see [Select a recording](select-a-recording).

## Single images

Still frames in BMP, JPEG, TIFF, PNG and FITS format. One file opens as a recording of one frame. Several files, selected together in the dialog or dropped on the window, open as one series with one frame per file, in natural order by name (`frame2` before `frame10`).

| Format | Endings | Notes |
|---|---|---|
| BMP, JPEG, TIFF, PNG | .bmp, .jpg .jpeg, .tif .tiff, .png | 8 bit and deeper (up to 16 bit), mono and color; alpha is ignored |
| FITS | .fit, .fits, .fts | Mono and color (three planes) |

All frames of a series must have the size and the color layout of the first one. See [Select a recording](select-a-recording).

## Wavelet scheme files

The settings of the wavelet layers can be stored in small `.rwv` files, see [Wavelet sharpening](wavelet-sharpening). Project files end in `.sidereaplanets`, see [Save and export](save-and-export).
