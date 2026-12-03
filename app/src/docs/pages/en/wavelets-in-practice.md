---
title: Wavelets in practice
group: Processing
order: 40.5
---
# Wavelets in practice

A walk through the Wavelets step with example values: what each field does, how to find good values for your own stack, and what to do when something looks wrong. The full list of controls is on [Wavelet sharpening](wavelet-sharpening); words you do not know are in the [Glossary](glossary).

> The values below are **starting points**, not rules. Every recording is different: noise, sharpness of the stack and size of the planet change what looks good. Judge by eye in the preview, at 100 % zoom.

## What the layers hold

The stack is split into six layers by the size of the structures. With the start settings (Layer spacing Linear), roughly:

| Layer | What it holds | Raise it to |
|---|---|---|
| 1 | The finest detail, and the finest grain of the picture | Make small details and edges crisper |
| 2 | Fine detail, the edges of small markings | Crisper markings |
| 3 | Medium structures: the edges of cloud bands, small spots, craters | Bring out bands and contrast in them |
| 4 to 6 | Coarse structures: broad bands, gradients, the glow near the edge of the disk | Rarely needed. Raising them gives more local contrast and can look harsh |

Layer 1 holds the finest noise. Layers 2 to 6 hold only structures of their own size, so you can raise layer 2 and 3 without making the grain stronger.

## What each field does

| Field | What it does | Typical values |
|---|---|---|
| Check box | Off leaves the layer as it is, whatever the other fields say | On |
| Slider (the number under it) | How strongly the layer is applied. 1.0 changes nothing, higher is sharper, 0 removes the layer | Layer 1: 3 to 8. Layers 2 and 3: 1.5 to 4. Layers 4 to 6: 1.0 |
| **Denoise** | Removes weak detail of the layer before it is strengthened. Weak is judged against the noise on the planet. 0 is off | 0 to 1.0 on layers 1 to 3. Above 2 the layer is almost empty |
| **Sharpen** | The width of the smoothing that cuts the layer out of the image: wider catches more of the finest detail and noise in this layer. It does not change the strength; the slider does | 0.100 (start). 0.15 to 0.20 on layer 1 to catch more noise |

What different Denoise values do, measured on the Jupiter test stack: with layer 1 at Denoise 0.25, 73 % of the layer is left on the planet; at 1.0 it is 23 %; at 3.0 nothing is left. Doubling Denoise from 1.0 to 2.0 therefore takes away most of the rest, so work in small steps.

## A first pass, step by step

1. Run **Stack** and open the Wavelets step. Keep **Color** on. If the picture has color noise, also tick **Sharpen brightness only**: then only the brightness is sharpened.
2. Look at the preview at 100 %. Show the preview area with **Show Preview Area** if you do not see it.
3. Raise the slider of **layer 1** to about 3. The finest detail gets crisper. Raise it step by step until the grain starts to disturb, then go back a little.
4. Raise **layer 2** to about 2, then **layer 3** to about 2. Watch the edges of the cloud bands: they should get crisper, not harder.
5. If grain shows, take it out in layer 1: set **Denoise** of layer 1 to 0.5 and raise it until the grain is calm but fine markings are still there.
6. Compare with **Before** in the **Before/After** switch.
7. Press **Do All**. It applies the values to the whole image and opens the Save step.

## Example values

| Case | Layer 1 | Layer 2 | Layer 3 | Layers 4 to 6 | Denoise (layer 1) | Sharpen (layer 1) |
|---|---|---|---|---|---|---|
| Gentle start, any planet | 3.0 | 2.0 | 1.5 | 1.0 | 0 | 0.100 |
| Sharp stack of a large planet, such as Jupiter | 6.0 | 3.0 | 3.0 | 1.0 | 0 to 0.5 | 0.100 |
| Small planet, such as Saturn | 6.0 | 3.0 | 3.0 | 1.0 | 0.5 to 1.0 | 0.100 |
| Grainy stack | 6.0 | 2.5 | 2.0 | 1.0 | 1.0 | 0.200 |

Everything not named stays at the start value (Denoise 0, Sharpen 0.100, slider 1.0). With layers 1 to 3 at 6.0, 3.0 and 3.0 the planet looks clearly sharper than the stack but not harsh on both test recordings (Jupiter and Saturn); use that as the reference when you try other values.

## Taking out noise

There are three tools. Use the first two before **Do All**, the third afterwards:

- **Denoise of a layer.** Removes what is weak in that layer, before the layer is raised. Best for layers 1 and 2.
- **Sharpen of layer 1.** Raise it from 0.10 to 0.15 and then 0.20 (with Default the field ends at 0.16) and pull the slider of layer 1 down a little: more of the grain is in layer 1 now, so it leaves with it. The price is a little less of the finest detail.
- **Denoise (%) on the card Denoise/Deringing** (Adjustments, see [Color and tones](color-and-tones)). Works on the finished picture and also reaches grain a few pixels wide, which raising layers 2 and 3 can leave. A value around 40 % is a good start.

## When something looks wrong

| What you see | What to do |
|---|---|
| Grainy, noisy planet | Lower layer 1, set Denoise of layer 1 to 0.5 to 1.0, or raise Sharpen of layer 1 to 0.15 to 0.20 (with Default at most 0.16). Then Denoise (%) on the card at about 40 % |
| Blotchy, patchy surface | Lower layer 3, or use Denoise (%) on the card |
| Dark or bright ring around the planet | Lower layers 1 and 2, then use **Deringing** on the card Denoise/Deringing |
| Looks smooth like plastic, fine markings gone | Denoise is too high: lower it, or lower Denoise (%) on the card |
| Nothing changes | The check box of the layer is off, its slider is still 1.0, or Sharpen is 0 (then the layer is empty) |
| Colors look noisy | Tick **Sharpen brightness only** |

## Advanced settings in short

Under **Advanced** you can change how the layers are cut. The defaults are a good choice for most stacks:

- **Layer spacing**: Linear (the layers grow evenly) or Dyadic (each layer doubles). Dyadic makes layers 5 and 6 much coarser.
- **Wavelet filter**: Gaussian (default) or Default (a different smoothing). Gaussian keeps the finest grain in layer 1, which makes Denoise there effective.
- **First layer size** and **Size step**: the size of layer 1 and how much each further layer grows.

Values you like can be kept with **Save Scheme…** and used again with **Load Scheme…**, see [Wavelet sharpening](wavelet-sharpening).
