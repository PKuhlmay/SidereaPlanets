//! Alignment points, registration of frames against a reference and quality rating.
//!
//! The algorithms here are our own and are checked by regression tests against stored reference results.

use crate::{
    Image,
    batch::{Stop, batch_size, for_each_batch},
};
use rayon::prelude::*;

/// How the pixel value of a candidate point is tested against *Lo* and *Hi*.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IntensityMode {
    /// The centre pixel.
    #[default]
    Default,
    /// The mean of the 3x3 pixels around the centre.
    Area3x3,
    /// The darkest of the 3x3 pixels around the centre.
    LowestPixel,
}

/// The *Region of Interest* (*R.o.Interest*): the rectangle of the frame that alignment is based on,
/// in pixels from the top left corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Roi {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Roi {
    /// The part of the region that lies inside a frame of `width` x `height`; `None` if nothing is left.
    pub fn clamp(self, width: u32, height: u32) -> Option<Roi> {
        let x1 = self.x.saturating_add(self.width).min(width);
        let y1 = self.y.saturating_add(self.height).min(height);
        (self.x < x1 && self.y < y1).then(|| Roi {
            x: self.x,
            y: self.y,
            width: x1 - self.x,
            height: y1 - self.y,
        })
    }
}

/// Settings of *Set Alignpoints* with its defaults (`docs/ui.md`).
#[derive(Debug, Clone, PartialEq)]
pub struct PointParams {
    /// *Minimum distance between* two points, in pixels. The boxes of two points must not reach into
    /// each other's search range, so [`max_movement`](Self::max_movement) comes on top of it, see
    /// [`find_alignpoints`].
    pub min_distance: u32,
    /// *Max Alignpoint movement*, in pixels.
    pub max_movement: u32,
    /// Only look for points inside this region; *Min distance from edge* then counts from its edges.
    pub roi: Option<Roi>,
    /// *Min distance from edge*, in pixels.
    pub edge_distance: u32,
    pub intensity: IntensityMode,
    /// *Lo* and *Hi* on a 0..=255 scale.
    pub lo: f32,
    pub hi: f32,
    /// *Alignmentbox size*; the structure of a point is measured inside this box.
    pub box_size: u32,
}

impl Default for PointParams {
    fn default() -> Self {
        Self {
            min_distance: 30,
            max_movement: 5,
            roi: None,
            edge_distance: 20,
            intensity: IntensityMode::Default,
            lo: 30.0,
            hi: 230.0,
            box_size: 30,
        }
    }
}

/// A place in the reference frame that is tracked through all frames.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlignPoint {
    pub x: u32,
    pub y: u32,
    /// How well the box around the point can be tracked in both directions; larger is easier.
    pub strength: f32,
}

/// Candidate positions are scanned on this pixel grid, which is plenty for points 30 px apart.
const SCAN_STEP: usize = 2;

/// Finds all points that satisfy the spacing rules, strongest first. The *Threshold* slider
/// then drops the weakest ones, see [`apply_threshold`].
///
/// Two points are at least `min_distance + max_movement` apart in both directions at once (square
/// boxes, no overlap of the search ranges). This is a design choice: with the default settings
/// (30 + 5 = 35 pixels) it finds 87 points on reference case R1 (Jupiter test recording).
pub fn find_alignpoints(frame: &Image, params: &PointParams) -> Vec<AlignPoint> {
    let luma = frame.to_luma();
    let (w, h) = (luma.width as usize, luma.height as usize);
    let area = match params.roi {
        Some(roi) => match roi.clamp(luma.width, luma.height) {
            Some(roi) => roi,
            None => return Vec::new(),
        },
        None => Roi {
            x: 0,
            y: 0,
            width: luma.width,
            height: luma.height,
        },
    };
    let edge = params.edge_distance as usize;
    if area.width as usize <= 2 * edge || area.height as usize <= 2 * edge || w < 3 || h < 3 {
        return Vec::new();
    }
    let (x0, y0) = (area.x as usize + edge, area.y as usize + edge);
    let (x1, y1) = (
        (area.x + area.width) as usize - edge,
        (area.y + area.height) as usize - edge,
    );
    let structure = StructureSums::new(&luma.data, w, h);
    let half = (params.box_size / 2) as usize;
    let (lo, hi) = (params.lo / 255.0, params.hi / 255.0);

    let mut candidates: Vec<AlignPoint> = Vec::new();
    for y in (y0..y1).step_by(SCAN_STEP) {
        for x in (x0..x1).step_by(SCAN_STEP) {
            let value = match params.intensity {
                IntensityMode::Default => luma.data[y * w + x],
                IntensityMode::Area3x3 => {
                    let (sum, n) = neighbours(&luma.data, w, h, x, y)
                        .fold((0.0, 0.0), |(s, n), v| (s + v, n + 1.0));
                    sum / n
                }
                IntensityMode::LowestPixel => {
                    neighbours(&luma.data, w, h, x, y).fold(f32::MAX, f32::min)
                }
            };
            if value < lo || value > hi {
                continue;
            }
            candidates.push(AlignPoint {
                x: x as u32,
                y: y as u32,
                strength: structure.strength(x, y, half) as f32,
            });
        }
    }
    candidates.sort_by(|a, b| {
        b.strength
            .total_cmp(&a.strength)
            .then(a.y.cmp(&b.y))
            .then(a.x.cmp(&b.x))
    });

    let spacing = params.min_distance + params.max_movement;
    let mut chosen: Vec<AlignPoint> = Vec::new();
    for c in candidates {
        let far_enough = chosen
            .iter()
            .all(|p| p.x.abs_diff(c.x).max(p.y.abs_diff(c.y)) >= spacing);
        if far_enough {
            chosen.push(c);
        }
    }
    chosen
}

/// The pixels of the 3x3 neighbourhood that lie inside the image.
fn neighbours(data: &[f32], w: usize, h: usize, x: usize, y: usize) -> impl Iterator<Item = f32> {
    (y.saturating_sub(1)..=(y + 1).min(h - 1)).flat_map(move |yy| {
        (x.saturating_sub(1)..=(x + 1).min(w - 1)).map(move |xx| data[yy * w + xx])
    })
}

/// Share of the points the *Threshold* slider drops after *Set Alignpoints*: about a tenth (a design choice).
const DEFAULT_DROP_SHARE: f32 = 0.10;

/// The *Threshold* slider position after *Set Alignpoints*, see [`DEFAULT_DROP_SHARE`].
pub fn default_threshold(point_count: usize) -> usize {
    (point_count as f32 * DEFAULT_DROP_SHARE).round() as usize
}

/// Drops the `threshold` weakest points (`points` must be sorted strongest first).
pub fn apply_threshold(points: &[AlignPoint], threshold: usize) -> &[AlignPoint] {
    &points[..points.len().saturating_sub(threshold)]
}

/// The points that lie inside `region` (its right and bottom edge excluded), in their order: *Keep Alignpoints inside ScanFrame*.
pub fn points_inside(points: &[AlignPoint], region: Roi) -> Vec<AlignPoint> {
    let inside = |p: &AlignPoint| {
        p.x >= region.x
            && p.y >= region.y
            && p.x < region.x.saturating_add(region.width)
            && p.y < region.y.saturating_add(region.height)
    };
    points.iter().copied().filter(inside).collect()
}

/// Summed area tables of the gradient products, to measure structure in a box in constant time.
struct StructureSums {
    stride: usize,
    height: usize,
    /// Tables for `gx * gx`, `gy * gy` and `gx * gy`.
    tables: [Vec<f64>; 3],
}

impl StructureSums {
    fn new(luma: &[f32], w: usize, h: usize) -> Self {
        let at = |x: usize, y: usize| f64::from(luma[y * w + x]);
        let stride = w + 1;
        let mut tables = [(); 3].map(|()| vec![0.0; stride * (h + 1)]);
        for y in 0..h {
            let mut rows = [0.0; 3];
            for x in 0..w {
                let gx = if x > 0 && x + 1 < w {
                    (at(x + 1, y) - at(x - 1, y)) / 2.0
                } else {
                    0.0
                };
                let gy = if y > 0 && y + 1 < h {
                    (at(x, y + 1) - at(x, y - 1)) / 2.0
                } else {
                    0.0
                };
                for (row, product) in rows.iter_mut().zip([gx * gx, gy * gy, gx * gy]) {
                    *row += product;
                }
                for (table, row) in tables.iter_mut().zip(rows) {
                    table[(y + 1) * stride + x + 1] = table[y * stride + x + 1] + row;
                }
            }
        }
        Self {
            stride,
            height: h,
            tables,
        }
    }

    /// How well the box of `2 * half` pixels around `(x, y)` can be tracked in both directions: the
    /// smaller eigenvalue of the summed structure tensor. A straight edge, which lets a match slide
    /// along it, scores close to zero.
    fn strength(&self, x: usize, y: usize, half: usize) -> f64 {
        let x0 = x.saturating_sub(half);
        let y0 = y.saturating_sub(half);
        let x1 = (x + half).min(self.stride - 1);
        let y1 = (y + half).min(self.height);
        let sum = |t: &Vec<f64>| {
            let at = |xx: usize, yy: usize| t[yy * self.stride + xx];
            at(x1, y1) - at(x0, y1) - at(x1, y0) + at(x0, y0)
        };
        let [sxx, syy, sxy] = [&self.tables[0], &self.tables[1], &self.tables[2]].map(sum);
        (sxx + syy) / 2.0 - (((sxx - syy) / 2.0).powi(2) + sxy * sxy).sqrt()
    }
}

/// Settings of *Align* with its defaults (`docs/ui.md`).
#[derive(Debug, Clone, PartialEq)]
pub struct AlignParams {
    /// *Alignmentbox size*: edge of the square that is matched around each point.
    pub box_size: u32,
    /// *Max Alignpoint movement*: how far a point may move against the reference, in pixels.
    pub max_movement: u32,
    /// *Align by center of gravity* with its *Brightness threshold* on a 0..=255 scale; `None` is off. The drift of a frame then
    /// comes from the brightness centroid instead of the coarse correlation search, with no limit on its size. Our own design.
    pub centre_of_gravity: Option<f32>,
    /// *Scan Frames*: the rectangle in which the drift between frames is looked for. Everything outside it is ignored by the
    /// drift search (the correlation and the brightness centroid); the points themselves may lie anywhere. It replaces the
    /// region of interest for the drift. Our own design, see `docs/workflow.md`.
    pub scan_frame: Option<Roi>,
    /// *Estimate rotation*: fit a turn of the frame about the middle of the points to their movements and follow it, see
    /// [`FieldRotation`]. Our own design, see `docs/workflow.md`.
    pub estimate_rotation: bool,
}

impl Default for AlignParams {
    fn default() -> Self {
        Self {
            box_size: 30,
            max_movement: 5,
            centre_of_gravity: None,
            scan_frame: None,
            estimate_rotation: false,
        }
    }
}

/// The zero-mean patch around a point in the reference frame.
struct Template {
    x0: usize,
    y0: usize,
    data: Vec<f32>,
    norm: f32,
}

/// The reference frame reduced to what is needed to register other frames: one template per point.
pub struct Reference {
    params: AlignParams,
    width: u32,
    height: u32,
    points: Vec<AlignPoint>,
    /// `None` where the box does not fit into the frame or the patch is flat.
    templates: Vec<Option<Template>>,
    /// The whole frame at coarse scales, for the global shift.
    coarse: Vec<Level>,
    /// Brightness centroid of the reference frame when *Align by center of gravity* is on, inside the scan frame if there is one.
    centroid: Option<(f64, f64)>,
    /// The scan frame, clamped to the frame: the part in which the brightness centroid is taken.
    scan_frame: Option<Roi>,
}

/// A frame drifts between exposures. The drift is found at coarse scales first, so that the points
/// only have to search a few pixels. This is the largest drift that is followed, in pixels.
const MAX_DRIFT: i32 = 64;
/// Reduction factors of the coarse search, coarsest first.
const COARSE_FACTORS: [usize; 2] = [8, 2];

/// A luminance image reduced by `factor`.
struct Level {
    factor: usize,
    width: usize,
    height: usize,
    data: Vec<f32>,
    /// The cells `(x0, y0, x1, y1)` that the shift search compares: the region of interest, or the
    /// whole level.
    region: (i32, i32, i32, i32),
}

impl Level {
    fn new(luma: &Image, factor: usize, roi: Option<Roi>) -> Self {
        let (w, h) = (luma.width as usize, luma.height as usize);
        let (cw, ch) = (w / factor, h / factor);
        let mut data = vec![0.0; cw * ch];
        for y in 0..ch {
            for x in 0..cw {
                let mut sum = 0.0;
                for yy in y * factor..(y + 1) * factor {
                    sum += luma.data[yy * w + x * factor..yy * w + (x + 1) * factor]
                        .iter()
                        .sum::<f32>();
                }
                data[y * cw + x] = sum / (factor * factor) as f32;
            }
        }
        let region = match roi {
            Some(r) => (
                (r.x as usize / factor) as i32,
                (r.y as usize / factor) as i32,
                ((r.x + r.width) as usize).div_ceil(factor).min(cw) as i32,
                ((r.y + r.height) as usize).div_ceil(factor).min(ch) as i32,
            ),
            None => (0, 0, cw as i32, ch as i32),
        };
        Self {
            factor,
            width: cw,
            height: ch,
            data,
            region,
        }
    }
}

/// The brightness centroid `(x, y)` of a luminance image: every pixel weighs by how far it lies above `threshold` (0..=255), pixels
/// at or below it do not count. Only the pixels inside `area` are looked at, if there is one. `None` if no pixel is above it.
fn centroid(luma: &Image, threshold: f32, area: Option<Roi>) -> Option<(f64, f64)> {
    let t = f64::from(threshold) / 255.0;
    let w = luma.width as usize;
    let (mut sum, mut sx, mut sy) = (0.0f64, 0.0f64, 0.0f64);
    for (y, row) in luma.data.chunks_exact(w.max(1)).enumerate() {
        if area.is_some_and(|a| y < a.y as usize || y >= (a.y + a.height) as usize) {
            continue;
        }
        let from = area.map_or(0, |a| a.x as usize);
        let to = area.map_or(w, |a| ((a.x + a.width) as usize).min(w));
        for (x, &v) in row.iter().enumerate().take(to).skip(from) {
            let weight = f64::from(v) - t;
            if weight > 0.0 {
                sum += weight;
                sx += weight * x as f64;
                sy += weight * y as f64;
            }
        }
    }
    (sum > 0.0).then(|| (sx / sum, sy / sum))
}

/// The integer shift `(dx, dy)` within `radius` of `centre` for which `img` shifted by it matches
/// `reference` best, by normalised correlation over the overlap inside the reference's region.
fn best_shift(reference: &Level, img: &Level, centre: (i32, i32), radius: i32) -> (i32, i32) {
    let w = reference.width as i32;
    let (rx0, ry0, rx1, ry1) = reference.region;
    let mut best = (f32::NEG_INFINITY, centre);
    for dy in centre.1 - radius..=centre.1 + radius {
        for dx in centre.0 - radius..=centre.0 + radius {
            let (x0, x1) = (rx0.max(-dx), rx1.min(w - dx));
            let (y0, y1) = (ry0.max(-dy), ry1.min(reference.height as i32 - dy));
            if x1 <= x0 || y1 <= y0 || (x1 - x0) * (y1 - y0) < (rx1 - rx0) * (ry1 - ry0) / 4 {
                continue;
            }
            // Sums of many similar values cancel badly in f32 when the variance is taken from them.
            let (mut sa, mut sb, mut saa, mut sbb, mut sab) =
                (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
            for y in y0..y1 {
                let ra = &reference.data[(y * w + x0) as usize..(y * w + x1) as usize];
                let rb =
                    &img.data[((y + dy) * w + x0 + dx) as usize..((y + dy) * w + x1 + dx) as usize];
                for (&a, &b) in ra.iter().zip(rb) {
                    let (a, b) = (f64::from(a), f64::from(b));
                    sa += a;
                    sb += b;
                    saa += a * a;
                    sbb += b * b;
                    sab += a * b;
                }
            }
            let n = f64::from((x1 - x0) * (y1 - y0));
            let (va, vb) = (saa - sa * sa / n, sbb - sb * sb / n);
            if va > 1e-9 && vb > 1e-9 {
                let ncc = ((sab - sa * sb / n) / (va * vb).sqrt()) as f32;
                if ncc > best.0 {
                    best = (ncc, (dx, dy));
                }
            }
        }
    }
    best.1
}

impl Reference {
    pub fn new(frame: &Image, points: &[AlignPoint], params: &AlignParams) -> Self {
        Self::with_roi(frame, points, params, None)
    }

    /// Like [`Reference::new`], but the drift between frames is measured inside `roi` only, so that
    /// parts of the frame outside it (a moon, the frame border, hot pixels) do not matter. The
    /// points should lie inside the region as well, see [`PointParams::roi`].
    pub fn with_roi(
        frame: &Image,
        points: &[AlignPoint],
        params: &AlignParams,
        roi: Option<Roi>,
    ) -> Self {
        let luma = frame.to_luma();
        let roi = roi.and_then(|r| r.clamp(frame.width, frame.height));
        let scan_frame = params
            .scan_frame
            .and_then(|r| r.clamp(frame.width, frame.height));
        // The drift is looked for in the scan frame, or else in the region of interest.
        let drift_region = scan_frame.or(roi);
        let (w, h) = (luma.width as usize, luma.height as usize);
        let size = params.box_size as usize;
        let templates = points
            .iter()
            .map(|p| {
                let x0 = (p.x as usize).checked_sub(size / 2)?;
                let y0 = (p.y as usize).checked_sub(size / 2)?;
                if x0 + size > w || y0 + size > h {
                    return None;
                }
                let mut data = patch(&luma.data, w, x0, y0, size);
                let mean = data.iter().map(|&v| f64::from(v)).sum::<f64>() / data.len() as f64;
                data.iter_mut()
                    .for_each(|v| *v = (f64::from(*v) - mean) as f32);
                let norm = data
                    .iter()
                    .map(|&v| f64::from(v).powi(2))
                    .sum::<f64>()
                    .sqrt() as f32;
                // A patch without structure only holds noise, nothing to track.
                (norm > 1e-3).then_some(Template { x0, y0, data, norm })
            })
            .collect();
        Self {
            params: params.clone(),
            width: frame.width,
            height: frame.height,
            points: points.to_vec(),
            templates,
            centroid: params
                .centre_of_gravity
                .and_then(|threshold| centroid(&luma, threshold, scan_frame)),
            scan_frame,
            coarse: COARSE_FACTORS
                .iter()
                .filter(|&&f| {
                    let (rw, rh) =
                        drift_region.map_or((w, h), |r| (r.width as usize, r.height as usize));
                    rw / f >= 16 && rh / f >= 16
                })
                .map(|&f| Level::new(&luma, f, drift_region))
                .collect(),
        }
    }

    /// How far `luma` has drifted against the reference, in whole pixels: from the brightness centroids when *Align by center of
    /// gravity* is on, otherwise by correlation at coarse scales.
    fn global_shift(&self, luma: &Image) -> (i32, i32) {
        // With nothing above the threshold, in the reference or in this frame, the correlation search still has a go.
        if let Some(((rx, ry), (fx, fy))) = self.params.centre_of_gravity.and_then(|threshold| {
            self.centroid
                .zip(centroid(luma, threshold, self.scan_frame))
        }) {
            return ((fx - rx).round() as i32, (fy - ry).round() as i32);
        }
        let mut shift = (0, 0);
        let mut radius = MAX_DRIFT / COARSE_FACTORS[0] as i32;
        for level in &self.coarse {
            let img = Level::new(luma, level.factor, None);
            let f = level.factor as i32;
            let found = best_shift(level, &img, (shift.0 / f, shift.1 / f), radius);
            shift = (found.0 * f, found.1 * f);
            radius = 3;
        }
        shift
    }

    pub fn points(&self) -> &[AlignPoint] {
        &self.points
    }
}

fn patch(luma: &[f32], w: usize, x0: usize, y0: usize, size: usize) -> Vec<f32> {
    (y0..y0 + size)
        .flat_map(|y| luma[y * w + x0..y * w + x0 + size].iter().copied())
        .collect()
}

/// Where one point of the reference was found in another frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointShift {
    pub dx: f32,
    pub dy: f32,
    /// Normalised correlation of the best match, `-1.0..=1.0`.
    pub score: f32,
    /// The best match lies on the border of the search range, the true movement may be larger.
    pub at_limit: bool,
    /// Sharpness of the box around the point in this frame, larger is better; see
    /// [`FrameAlignment::quality`]. Used by the limit mode *Frames/Apoint*.
    pub quality: f32,
}

/// The turn of a frame against the reference (*Estimate rotation*): a point `p` of the reference moves by
/// `shift + (R(angle) - 1) * (p - pivot)`, where `shift` is the shift of the frame as a whole, see
/// [`FrameAlignment::model_shift`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldRotation {
    /// In radians, in image coordinates (y points down): positive turns the picture clockwise on the screen.
    pub angle: f32,
    /// The centre of the turn: the middle of the points that were tracked.
    pub pivot: (f32, f32),
}

/// Result of registering one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct FrameAlignment {
    /// Median movement of all points, the shift of the frame as a whole. With a [`rotation`](Self::rotation) it is the movement of
    /// its pivot.
    pub shift: (f32, f32),
    /// The turn of the frame; `None` while *Estimate rotation* is off or too few points were tracked to tell.
    pub rotation: Option<FieldRotation>,
    /// One entry per point of the reference; `None` where it could not be tracked.
    pub points: Vec<Option<PointShift>>,
    /// Sharpness of the frame, larger is better: the mean of the quality of its tracked points. Only
    /// the order and the ratios matter.
    pub quality: f32,
    /// Mean distance of the points from the frame shift, in pixels: how much the picture is distorted.
    pub difference: f32,
}

impl FrameAlignment {
    /// The movement the frame as a whole gives the point at `(x, y)` of the reference: the shift, and with a rotation the
    /// turn about its pivot on top. What a point moves beyond this is the distortion of the picture.
    pub fn model_shift(&self, x: f32, y: f32) -> (f32, f32) {
        model_shift(self.shift, self.rotation, x, y)
    }
}

/// `shift + (R(angle) - 1) * ((x, y) - pivot)`, or just `shift` without a rotation.
fn model_shift(shift: (f32, f32), rotation: Option<FieldRotation>, x: f32, y: f32) -> (f32, f32) {
    let Some(r) = rotation else { return shift };
    let (sin, cos) = r.angle.sin_cos();
    let (u, v) = (x - r.pivot.0, y - r.pivot.1);
    (
        shift.0 + (cos - 1.0) * u - sin * v,
        shift.1 + sin * u + (cos - 1.0) * v,
    )
}

/// Fewest tracked points that tell a turn from scatter.
const MIN_POINTS_FOR_ROTATION: usize = 3;
/// How often the points are searched again around where the turn puts them, see [`Reference::align_frame`].
const ROTATION_PASSES: usize = 2;

impl Reference {
    /// Finds every point of the reference in `frame` and rates the frame. The points are matched in
    /// parallel.
    pub fn align_frame(&self, frame: &Image) -> FrameAlignment {
        let luma = frame.to_luma();
        let same_size = frame.width == self.width && frame.height == self.height;
        let drift = if same_size {
            self.global_shift(&luma)
        } else {
            (0, 0)
        };
        let mut matches: Vec<Option<PointShift>> = if same_size {
            self.templates
                .par_iter()
                .map(|t| t.as_ref().and_then(|t| self.match_point(t, &luma, drift)))
                .collect()
        } else {
            vec![None; self.points.len()]
        };

        // With *Estimate rotation* the turn is fitted to the points that were found, and the points are then searched again
        // around where the turn puts them: those far from the pivot move beyond the search range of the frame's drift alone. A
        // fit from the few points near the pivot is rough, so this repeats until the places no longer change.
        let mut fit = None;
        if self.params.estimate_rotation && same_size {
            fit = self.fit_rotation(&matches);
            let mut searched = vec![drift; self.points.len()];
            for _ in 0..ROTATION_PASSES {
                let Some((shift, rotation)) = fit else { break };
                let places: Vec<(i32, i32)> = self
                    .points
                    .iter()
                    .map(|p| {
                        let (dx, dy) = model_shift(shift, Some(rotation), p.x as f32, p.y as f32);
                        (dx.round() as i32, dy.round() as i32)
                    })
                    .collect();
                if places == searched {
                    break;
                }
                let again: Vec<Option<PointShift>> = self
                    .templates
                    .par_iter()
                    .zip(&places)
                    .map(|(t, &place)| t.as_ref().and_then(|t| self.match_point(t, &luma, place)))
                    .collect();
                // A point that is not found at its new place keeps the match it had.
                for (old, new) in matches.iter_mut().zip(again) {
                    if new.is_some() {
                        *old = new;
                    }
                }
                searched = places;
                fit = self.fit_rotation(&matches).or(fit);
            }
        }

        let (shift, rotation) = match fit {
            Some((shift, rotation)) => (shift, Some(rotation)),
            None => (
                (
                    median(matches.iter().flatten().map(|m| m.dx)),
                    median(matches.iter().flatten().map(|m| m.dy)),
                ),
                None,
            ),
        };
        let difference = {
            let (sum, n) = self
                .points
                .iter()
                .zip(&matches)
                .filter_map(|(p, m)| Some((p, m.as_ref()?)))
                .fold((0.0, 0), |(s, n), (p, m)| {
                    let (mx, my) = model_shift(shift, rotation, p.x as f32, p.y as f32);
                    (s + (m.dx - mx).hypot(m.dy - my), n + 1)
                });
            if n > 0 { sum / n as f32 } else { 0.0 }
        };
        FrameAlignment {
            shift,
            rotation,
            quality: self.rate_points(&luma, &mut matches),
            points: matches,
            difference,
        }
    }

    /// Fits the turn of the frame to the points that were found: the shift of the frame as a whole (at the pivot) and the
    /// [`FieldRotation`]. Points on the border of their search range are left out, they only say that the movement is at least
    /// that large. The fit is least squares on the movements about the middle of the points; points that sit far from the result
    /// (a wrong match) are dropped and the fit repeated. `None` with fewer than three points or points that all lie at one place.
    fn fit_rotation(&self, matches: &[Option<PointShift>]) -> Option<((f32, f32), FieldRotation)> {
        // (position in the reference, movement)
        let mut used: Vec<((f64, f64), (f64, f64))> = self
            .points
            .iter()
            .zip(matches)
            .filter_map(|(p, m)| {
                let m = m.as_ref().filter(|m| !m.at_limit)?;
                Some((
                    (f64::from(p.x), f64::from(p.y)),
                    (f64::from(m.dx), f64::from(m.dy)),
                ))
            })
            .collect();
        let mut best = None;
        // The first fit and two rounds without the outliers.
        for _ in 0..3 {
            if used.len() < MIN_POINTS_FOR_ROTATION {
                break;
            }
            let n = used.len() as f64;
            let pivot = (
                used.iter().map(|(p, _)| p.0).sum::<f64>() / n,
                used.iter().map(|(p, _)| p.1).sum::<f64>() / n,
            );
            let mean = (
                used.iter().map(|(_, d)| d.0).sum::<f64>() / n,
                used.iter().map(|(_, d)| d.1).sum::<f64>() / n,
            );
            // The turn that takes every point `q` from the pivot to where it was found, `q + d - mean`.
            let (mut cross, mut dot, mut spread) = (0.0f64, 0.0f64, 0.0f64);
            for &(p, d) in &used {
                let (qx, qy) = (p.0 - pivot.0, p.1 - pivot.1);
                let (vx, vy) = (qx + d.0 - mean.0, qy + d.1 - mean.1);
                cross += qx * vy - qy * vx;
                dot += qx * vx + qy * vy;
                spread += qx * qx + qy * qy;
            }
            if spread < 1.0 {
                break;
            }
            let angle = cross.atan2(dot);
            let (sin, cos) = angle.sin_cos();
            let turn = |p: (f64, f64)| {
                let (qx, qy) = (p.0 - pivot.0, p.1 - pivot.1);
                ((cos - 1.0) * qx - sin * qy, sin * qx + (cos - 1.0) * qy)
            };
            let left_over: Vec<(f64, f64)> = used
                .iter()
                .map(|&(p, d)| {
                    let t = turn(p);
                    (d.0 - t.0, d.1 - t.1)
                })
                .collect();
            let shift = (
                f64::from(median(left_over.iter().map(|d| d.0 as f32))),
                f64::from(median(left_over.iter().map(|d| d.1 as f32))),
            );
            best = Some((
                (shift.0 as f32, shift.1 as f32),
                FieldRotation {
                    angle: angle as f32,
                    pivot: (pivot.0 as f32, pivot.1 as f32),
                },
            ));
            let miss: Vec<f64> = left_over
                .iter()
                .map(|d| (d.0 - shift.0).hypot(d.1 - shift.1))
                .collect();
            let cut = (2.5 * f64::from(median(miss.iter().map(|&m| m as f32)))).max(0.5);
            let kept: Vec<_> = used
                .iter()
                .zip(&miss)
                .filter(|&(_, &m)| m <= cut)
                .map(|(u, _)| *u)
                .collect();
            if kept.len() == used.len() {
                break;
            }
            used = kept;
        }
        best
    }

    /// Searches `template` within the allowed movement and refines the best integer position to
    /// sub-pixel accuracy with a parabola through the correlation values around the peak.
    fn match_point(&self, t: &Template, frame: &Image, drift: (i32, i32)) -> Option<PointShift> {
        let (luma, w, h) = (&frame.data, frame.width as isize, frame.height as isize);
        let size = self.params.box_size as usize;
        let reach = self.params.max_movement as isize;
        // The whole search window has to lie inside the frame.
        let (cx, cy) = (
            t.x0 as isize + drift.0 as isize,
            t.y0 as isize + drift.1 as isize,
        );
        if cx < reach
            || cy < reach
            || cx + size as isize + reach > w
            || cy + size as isize + reach > h
        {
            return None;
        }
        let w = w as usize;
        let side = (2 * reach + 1) as usize;
        let mut surface = vec![f32::NEG_INFINITY; side * side];
        let n = (size * size) as f64;
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let x0 = (cx + dx) as usize;
                let y0 = (cy + dy) as usize;
                let (mut sum, mut sum_sq, mut dot) = (0.0f64, 0.0f64, 0.0f64);
                for row in 0..size {
                    let line = &luma[(y0 + row) * w + x0..(y0 + row) * w + x0 + size];
                    let tpl = &t.data[row * size..(row + 1) * size];
                    for (&f, &g) in line.iter().zip(tpl) {
                        let f = f64::from(f);
                        sum += f;
                        sum_sq += f * f;
                        dot += f * f64::from(g);
                    }
                }
                let var = sum_sq - sum * sum / n;
                if var > 1e-6 {
                    surface[(dy + reach) as usize * side + (dx + reach) as usize] =
                        (dot / (f64::from(t.norm) * var.sqrt())) as f32;
                }
            }
        }
        let (best, &score) = surface
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))?;
        if !score.is_finite() {
            return None;
        }
        let (bx, by) = (best % side, best / side);
        let at_limit = bx == 0 || by == 0 || bx == side - 1 || by == side - 1;
        let refine = |lo: f32, mid: f32, hi: f32| {
            let denom = lo - 2.0 * mid + hi;
            if denom < -1e-9 {
                ((lo - hi) / (2.0 * denom)).clamp(-0.5, 0.5)
            } else {
                0.0
            }
        };
        let (mut fx, mut fy) = (0.0, 0.0);
        if !at_limit {
            let s = |x: usize, y: usize| surface[y * side + x];
            if [s(bx - 1, by), s(bx + 1, by), s(bx, by - 1), s(bx, by + 1)]
                .iter()
                .all(|v| v.is_finite())
            {
                fx = refine(s(bx - 1, by), score, s(bx + 1, by));
                fy = refine(s(bx, by - 1), score, s(bx, by + 1));
            }
        }
        Some(PointShift {
            dx: (bx as isize - reach + drift.0 as isize) as f32 + fx,
            dy: (by as isize - reach + drift.1 as isize) as f32 + fy,
            score,
            at_limit,
            quality: 0.0,
        })
    }

    /// Rates every tracked point and returns the quality of the frame, the mean of those.
    ///
    /// The quality of a point is the mean gradient magnitude (central differences) of the frame smoothed with a
    /// Gaussian of sigma 0.5 pixel, inside its box at the position where it was found, relative to the mean brightness
    /// of the frame so that exposure does not matter. The smoothing keeps sensor noise from counting as detail: on a
    /// noisy recording the unsmoothed gradient ranks by noise as much as by sharpness (`docs/quality-measure.md`). The
    /// first version, without smoothing, correlated at Spearman 0.79 with an order obtained independently of this
    /// program on reference case R1; the squared gradient used before that gave 0.54.
    fn rate_points(&self, luma: &Image, matches: &mut [Option<PointShift>]) -> f32 {
        let (w, h) = (luma.width as isize, luma.height as isize);
        let half = (self.params.box_size / 2) as isize;
        let mean = luma.data.iter().sum::<f32>() / luma.data.len().max(1) as f32;
        let kernel = smoothing_kernel();
        let (mut total, mut count) = (0.0f64, 0u32);
        for (p, m) in self.points.iter().zip(matches.iter_mut()) {
            let Some(m) = m else { continue };
            let cx = p.x as isize + m.dx.round() as isize;
            let cy = p.y as isize + m.dy.round() as isize;
            let (sum, n) = smoothed_gradient_sum(
                &luma.data,
                (w as usize, h as usize),
                &kernel,
                (cx - half).max(1)..(cx + half).min(w - 1),
                (cy - half).max(1)..(cy + half).min(h - 1),
            );
            m.quality = if n == 0 || mean <= 0.0 {
                0.0
            } else {
                (sum / n as f64) as f32 / mean
            };
            total += f64::from(m.quality);
            count += 1;
        }
        if count == 0 {
            0.0
        } else {
            (total / f64::from(count)) as f32
        }
    }
}

/// Width (sigma, in pixels) of the Gaussian that smooths a frame before its sharpness is measured. Chosen in
/// `docs/quality-measure.md`: 0.5 never ranked worse than no smoothing on the recordings of the study and ranked
/// noisy ones better; larger values do better on noise but lose the fine detail that separates the frames of a clean
/// recording.
const SMOOTH_SIGMA: f32 = 0.5;

/// Taps of the smoothing kernel to either side of the centre; the weight beyond is below 0.1 %.
const SMOOTH_RADIUS: usize = 2;

/// Gaussian of [`SMOOTH_SIGMA`], [`SMOOTH_RADIUS`] taps to either side, normalised to a sum of 1.
fn smoothing_kernel() -> [f32; 2 * SMOOTH_RADIUS + 1] {
    let mut kernel = [0.0f32; 2 * SMOOTH_RADIUS + 1];
    for (i, tap) in kernel.iter_mut().enumerate() {
        let d = i as f32 - SMOOTH_RADIUS as f32;
        *tap = (-d * d / (2.0 * SMOOTH_SIGMA * SMOOTH_SIGMA)).exp();
    }
    let sum: f32 = kernel.iter().sum();
    kernel.map(|tap| tap / sum)
}

/// Sum of the gradient magnitudes (central differences) of the smoothed `luma` over the pixels `xs` x `ys`, and how many
/// pixels that is. The pixels must lie at least one pixel inside the frame; the smoothing reads beyond the box (and
/// repeats the edge pixels where the frame ends), and only the region that is needed is smoothed.
fn smoothed_gradient_sum(
    luma: &[f32],
    (w, h): (usize, usize),
    kernel: &[f32; 2 * SMOOTH_RADIUS + 1],
    xs: std::ops::Range<isize>,
    ys: std::ops::Range<isize>,
) -> (f64, u64) {
    if xs.is_empty() || ys.is_empty() {
        return (0.0, 0);
    }
    let r = SMOOTH_RADIUS as isize;
    // The gradient needs the smoothed value one pixel beyond the box on every side.
    let (x0, y0) = (xs.start - 1, ys.start - 1);
    let (sw, sh) = (
        (xs.end - xs.start + 2) as usize,
        (ys.end - ys.start + 2) as usize,
    );
    let clamp = |v: isize, len: usize| v.clamp(0, len as isize - 1) as usize;
    // Horizontal pass over the rows that the vertical pass reads.
    let mut rows = vec![0.0f32; sw * (sh + 2 * SMOOTH_RADIUS)];
    for (row, line) in rows.chunks_exact_mut(sw).enumerate() {
        let src = &luma[clamp(y0 - r + row as isize, h) * w..][..w];
        for (col, value) in line.iter_mut().enumerate() {
            *value = kernel
                .iter()
                .enumerate()
                .map(|(k, tap)| tap * src[clamp(x0 + col as isize + k as isize - r, w)])
                .sum();
        }
    }
    // Vertical pass.
    let mut smooth = vec![0.0f32; sw * sh];
    for (y, line) in smooth.chunks_exact_mut(sw).enumerate() {
        for (x, value) in line.iter_mut().enumerate() {
            *value = kernel
                .iter()
                .enumerate()
                .map(|(k, tap)| tap * rows[(y + k) * sw + x])
                .sum();
        }
    }
    let (mut sum, mut n) = (0.0f64, 0u64);
    for y in 1..sh - 1 {
        for x in 1..sw - 1 {
            let gx = (smooth[y * sw + x + 1] - smooth[y * sw + x - 1]) / 2.0;
            let gy = (smooth[(y + 1) * sw + x] - smooth[(y - 1) * sw + x]) / 2.0;
            sum += f64::from(gx.hypot(gy));
            n += 1;
        }
    }
    (sum, n)
}

fn median(values: impl Iterator<Item = f32>) -> f32 {
    let mut v: Vec<f32> = values.collect();
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    let mid = v.len() / 2;
    if v.len() % 2 == 1 {
        v[mid]
    } else {
        (v[mid - 1] + v[mid]) / 2.0
    }
}

/// What the *Limit* step keeps, after the frames are ordered by quality.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LimitMode {
    /// *Lowest Quality (%)*: frames whose quality is at least this share of the best frame's.
    LowestQuality(f32),
    /// *Best Frames (%)*: this share of the frames, the best ones.
    BestPercent(f32),
    /// *Best Frames*: this many frames, the best ones.
    BestCount(usize),
    /// *Frames/Apoint*: every point keeps its own best frames, this many. The frames that stay are
    /// all frames that at least one point keeps; see [`best_frames_per_point`] for who keeps which.
    /// Design choice: the count field is enabled for this mode only together with *Best Frames*.
    FramesPerPoint(usize),
}

/// Frame indices from best to worst quality. Equal quality keeps the frame order.
pub fn rank_by_quality(results: &[FrameAlignment]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..results.len()).collect();
    order.sort_by(|&a, &b| results[b].quality.total_cmp(&results[a].quality));
    order
}

/// For every point of the reference the `count` frames in which that point is sharpest (at least
/// one), best first. A point that was tracked in no frame gets an empty list.
pub fn best_frames_per_point(results: &[FrameAlignment], count: usize) -> Vec<Vec<usize>> {
    let point_count = results.iter().map(|r| r.points.len()).max().unwrap_or(0);
    let quality_at = |frame: usize, point: usize| {
        results[frame]
            .points
            .get(point)
            .copied()
            .flatten()
            .map(|m| m.quality)
    };
    (0..point_count)
        .map(|point| {
            let mut frames: Vec<usize> = (0..results.len())
                .filter(|&f| quality_at(f, point).is_some())
                .collect();
            frames.sort_by(|&a, &b| {
                let (qa, qb) = (quality_at(a, point), quality_at(b, point));
                qb.partial_cmp(&qa).unwrap_or(std::cmp::Ordering::Equal)
            });
            frames.truncate(count.max(1));
            frames
        })
        .collect()
}

/// The frames that stay after *Limit*, best first. At least one frame stays if there is any.
pub fn limit_frames(results: &[FrameAlignment], mode: LimitMode) -> Vec<usize> {
    let mut order = rank_by_quality(results);
    let keep = match mode {
        LimitMode::LowestQuality(percent) => {
            let best = order.first().map_or(0.0, |&i| results[i].quality);
            let floor = best * percent / 100.0;
            order
                .iter()
                .take_while(|&&i| results[i].quality >= floor)
                .count()
        }
        LimitMode::BestPercent(percent) => (results.len() as f32 * percent / 100.0).ceil() as usize,
        LimitMode::BestCount(count) => count,
        LimitMode::FramesPerPoint(count) => {
            let mut used = vec![false; results.len()];
            for frame in best_frames_per_point(results, count).into_iter().flatten() {
                used[frame] = true;
            }
            order.retain(|&i| used[i]);
            order.len()
        }
    };
    if order.is_empty() {
        // No point was tracked anywhere, so nothing was kept: fall back to the best frame.
        order = rank_by_quality(results);
    }
    order.truncate(keep.max(1));
    order
}

/// Why [`align_sequence`] stopped early.
#[derive(Debug, PartialEq, Eq)]
pub enum AlignError<E> {
    /// Reading a frame failed.
    Read(E),
    /// The progress callback asked to stop.
    Cancelled,
}

/// Whether a job goes on after a frame (or, for the wavelets, a layer).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Continue,
    Cancel,
}

/// Registers all frames against `reference`. The frames are read in recording order, one batch of about
/// one frame per thread of the current `rayon` pool at a time (`read` may borrow a file; the next batch is
/// read while the current one is registered, so memory holds two batches at most), and the frames of a
/// batch are registered in parallel. The result is the one of registering frame after frame: it does not
/// depend on the number of threads. `progress` receives 1, 2, 3, ... after each registered frame (once a
/// batch is done) and a cancel takes effect after that batch.
pub fn align_sequence<E: Send>(
    reference: &Reference,
    frame_count: u32,
    read: impl FnMut(u32) -> Result<Image, E> + Send,
    mut progress: impl FnMut(u32) -> Control + Send,
) -> Result<Vec<FrameAlignment>, AlignError<E>> {
    let indices: Vec<u32> = (0..frame_count).collect();
    // The channel count is not known before the first frame; assume the most common one with colour.
    let frame_bytes = reference.width as usize * reference.height as usize * 3 * 4;
    let mut results = Vec::with_capacity(frame_count as usize);
    for_each_batch(&indices, batch_size(frame_bytes), read, |frames| {
        let aligned: Vec<FrameAlignment> = frames
            .par_iter()
            .map(|frame| reference.align_frame(frame))
            .collect();
        for alignment in aligned {
            results.push(alignment);
            if progress(results.len() as u32) == Control::Cancel {
                return Control::Cancel;
            }
        }
        Control::Continue
    })
    .map_err(|stop| match stop {
        Stop::Read(error) => AlignError::Read(error),
        Stop::Cancelled => AlignError::Cancelled,
    })?;
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Smooth blobs of deterministic pseudo-random position, as a stand-in for a planetary surface.
    /// `shift` moves the content, so that a frame shifted by `(sx, sy)` is the exact sub-pixel
    /// resampling of the unshifted one. `blur` widens every blob.
    fn blobs(width: u32, height: u32, shift: (f32, f32), blur: f32) -> Image {
        blobs_mapped(width, height, |x, y| (x - shift.0, y - shift.1), blur)
    }

    /// The blobs seen through `source`, which says where in the unmoved picture the pixel `(x, y)` comes from.
    fn blobs_mapped(
        width: u32,
        height: u32,
        source: impl Fn(f32, f32) -> (f32, f32),
        blur: f32,
    ) -> Image {
        let mut seed = 12345u32;
        let mut rand = move || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / (1u32 << 24) as f32
        };
        let list: Vec<(f32, f32, f32, f32)> = (0..60)
            .map(|_| {
                (
                    rand() * width as f32,
                    rand() * height as f32,
                    3.0 + rand() * 4.0,
                    0.2 + rand() * 0.3,
                )
            })
            .collect();
        let mut img = Image::new(width, height, 1);
        for y in 0..height {
            for x in 0..width {
                let (px, py) = source(x as f32, y as f32);
                let v = 0.2
                    + list
                        .iter()
                        .map(|&(cx, cy, s, a)| {
                            let s = s + blur;
                            let d2 = (px - cx).powi(2) + (py - cy).powi(2);
                            a * 3.0 / s * (-d2 / (2.0 * s * s)).exp()
                        })
                        .sum::<f32>();
                img.data[(y * width + x) as usize] = v.min(0.9);
            }
        }
        img
    }

    /// A textured planet of radius 50 on a faintly noisy sky (about 15 of 255), its centre at `(150, 170) + shift`.
    fn planet(shift: (f32, f32)) -> Image {
        let (width, height) = (400u32, 300u32);
        let (cx, cy) = (150.0 + shift.0, 170.0 + shift.1);
        let mut img = Image::new(width, height, 1);
        let mut seed = 777u32;
        for y in 0..height {
            for x in 0..width {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let sky = 0.05 + 0.02 * ((seed >> 8) as f32 / (1u32 << 24) as f32);
                let (u, v) = (x as f32 - cx, y as f32 - cy);
                img.data[(y * width + x) as usize] = if u.hypot(v) < 50.0 {
                    // Bands and spots that move with the disc.
                    0.55 + 0.15 * (v * 0.35).sin() + 0.1 * (u * 0.21 + v * 0.13).cos()
                } else {
                    sky
                };
            }
        }
        img
    }

    fn planet_reference(centre_of_gravity: Option<f32>) -> (Image, Reference) {
        let frame = planet((0.0, 0.0));
        let points = find_alignpoints(&frame, &PointParams::default());
        let params = AlignParams {
            centre_of_gravity,
            ..AlignParams::default()
        };
        let reference = Reference::new(&frame, &points, &params);
        (frame, reference)
    }

    #[test]
    fn centre_of_gravity_follows_a_drift_beyond_the_coarse_search() {
        // 110 px is beyond MAX_DRIFT, the correlation search cannot reach it.
        let truth = (110.0, -40.0);
        let (_, reference) = planet_reference(Some(20.0));
        assert!(!reference.points().is_empty());
        let result = reference.align_frame(&planet(truth));
        assert!((result.shift.0 - truth.0).abs() < 0.3, "{:?}", result.shift);
        assert!((result.shift.1 - truth.1).abs() < 0.3, "{:?}", result.shift);
        let tracked = result.points.iter().flatten().count();
        assert!(
            tracked * 2 > result.points.len(),
            "tracked {tracked} of {}",
            result.points.len()
        );
    }

    #[test]
    fn centre_of_gravity_falls_back_to_the_search_when_nothing_is_bright_enough() {
        // No pixel reaches 255, so there is no centroid; the correlation search still finds a small drift.
        let truth = (20.0, 10.0);
        let (_, reference) = planet_reference(Some(255.0));
        let result = reference.align_frame(&planet(truth));
        assert!((result.shift.0 - truth.0).abs() < 0.3, "{:?}", result.shift);
        assert!((result.shift.1 - truth.1).abs() < 0.3, "{:?}", result.shift);
    }

    fn reference_of(frame: &Image) -> Reference {
        let points = find_alignpoints(frame, &PointParams::default());
        Reference::new(frame, &points, &AlignParams::default())
    }

    #[test]
    fn points_keep_distance_edge_and_intensity_range() {
        let frame = blobs(300, 240, (0.0, 0.0), 0.0);
        let params = PointParams::default();
        let points = find_alignpoints(&frame, &params);
        assert!(points.len() > 10);
        for (i, a) in points.iter().enumerate() {
            assert!(a.x >= params.edge_distance && a.x < 300 - params.edge_distance);
            assert!(a.y >= params.edge_distance && a.y < 240 - params.edge_distance);
            let value = frame.data[(a.y * 300 + a.x) as usize] * 255.0;
            assert!((params.lo..=params.hi).contains(&value), "value {value}");
            for b in &points[i + 1..] {
                let apart = a.x.abs_diff(b.x).max(a.y.abs_diff(b.y));
                assert!(
                    apart >= params.min_distance + params.max_movement,
                    "points {a:?} and {b:?} are {apart} apart"
                );
            }
        }
        assert!(points.windows(2).all(|w| w[0].strength >= w[1].strength));
    }

    #[test]
    fn intensity_range_excludes_too_bright_pixels() {
        let mut frame = blobs(300, 240, (0.0, 0.0), 0.0);
        // Everything left of x = 150 becomes too bright for Hi = 230.
        for y in 0..240usize {
            for x in 0..150usize {
                frame.data[y * 300 + x] = 1.0;
            }
        }
        let points = find_alignpoints(&frame, &PointParams::default());
        assert!(!points.is_empty());
        assert!(points.iter().all(|p| p.x >= 150), "{points:?}");
    }

    /// A bright quadrant on a dark field: a corner at (100, 100), or only the vertical edge
    /// at x = 100 when `edge_only` is set.
    fn quadrant(edge_only: bool) -> Image {
        let mut frame = Image::new(200, 200, 1);
        for y in 0..200usize {
            for x in 0..200usize {
                let bright = x >= 100 && (edge_only || y >= 100);
                frame.data[y * 200 + x] = if bright { 0.7 } else { 0.3 };
            }
        }
        frame
    }

    #[test]
    fn a_straight_edge_is_weaker_than_a_corner() {
        // A straight edge lets a match slide along it; only the corner pins the point down.
        let params = PointParams {
            min_distance: 60,
            ..PointParams::default()
        };
        let corner = find_alignpoints(&quadrant(false), &params)[0];
        let edge = find_alignpoints(&quadrant(true), &params)[0];
        assert!(
            corner.x.abs_diff(100) <= 15 && corner.y.abs_diff(100) <= 15,
            "{corner:?}"
        );
        assert!(
            edge.strength < corner.strength * 0.01,
            "{edge:?} vs {corner:?}"
        );
    }

    #[test]
    fn threshold_drops_the_weakest_points() {
        let points: Vec<AlignPoint> = (0..10)
            .map(|i| AlignPoint {
                x: i,
                y: 0,
                strength: 10.0 - i as f32,
            })
            .collect();
        let kept = apply_threshold(&points, 3);
        assert_eq!(kept.len(), 7);
        assert_eq!(kept.last().map(|p| p.x), Some(6));
        assert!(apply_threshold(&points, 99).is_empty());
        assert_eq!(default_threshold(91), 9);
        assert_eq!(default_threshold(100), 10);
        assert_eq!(default_threshold(0), 0);
    }

    #[test]
    fn sub_pixel_shift_beyond_the_point_search_range_is_recovered() {
        let reference = reference_of(&blobs(300, 240, (0.0, 0.0), 0.0));
        let truth = (21.4, -12.3);
        let result = reference.align_frame(&blobs(300, 240, truth, 0.0));
        assert!((result.shift.0 - truth.0).abs() < 0.2, "{:?}", result.shift);
        assert!((result.shift.1 - truth.1).abs() < 0.2, "{:?}", result.shift);
        let tracked = result.points.iter().flatten().count();
        assert!(tracked * 2 > result.points.len(), "tracked {tracked}");
        // Parabolic peak fitting is biased towards whole pixels, so single points scatter a little.
        assert!(result.difference < 0.5, "difference {}", result.difference);
    }

    #[test]
    fn unshifted_frame_has_no_shift_and_perfect_correlation() {
        let frame = blobs(300, 240, (0.0, 0.0), 0.0);
        let result = reference_of(&frame).align_frame(&frame);
        assert!(
            result.shift.0.abs() < 0.01 && result.shift.1.abs() < 0.01,
            "{:?}",
            result.shift
        );
        for m in result.points.iter().flatten() {
            assert!(m.score > 0.999 && !m.at_limit, "{m:?}");
        }
    }

    #[test]
    fn frame_of_other_size_tracks_nothing() {
        let reference = reference_of(&blobs(300, 240, (0.0, 0.0), 0.0));
        let result = reference.align_frame(&blobs(200, 200, (0.0, 0.0), 0.0));
        assert!(result.points.iter().all(Option::is_none));
    }

    #[test]
    fn blurred_frame_has_lower_quality() {
        let sharp = blobs(300, 240, (0.0, 0.0), 0.0);
        let reference = reference_of(&sharp);
        let q_sharp = reference.align_frame(&sharp).quality;
        let q_soft = reference
            .align_frame(&blobs(300, 240, (0.0, 0.0), 2.0))
            .quality;
        assert!(q_sharp > q_soft * 1.05, "{q_sharp} vs {q_soft}");
    }

    #[test]
    fn quality_does_not_depend_on_exposure() {
        let sharp = blobs(300, 240, (0.0, 0.0), 0.0);
        let reference = reference_of(&sharp);
        let mut dim = sharp.clone();
        dim.data.iter_mut().for_each(|v| *v *= 0.5);
        let a = reference.align_frame(&sharp).quality;
        let b = reference.align_frame(&dim).quality;
        assert!((a - b).abs() < a * 0.01, "{a} vs {b}");
    }

    /// `frame` plus uniform noise of the given amplitude (deterministic for a seed).
    fn with_noise(frame: &Image, amplitude: f32, seed: u32) -> Image {
        let mut state = seed.wrapping_mul(2654435761).wrapping_add(1);
        let mut out = frame.clone();
        for v in &mut out.data {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            *v += amplitude * (((state >> 8) as f32 / (1u32 << 24) as f32) - 0.5) * 2.0;
        }
        out
    }

    /// Spearman rank correlation of two series (no ties expected).
    fn rank_correlation(a: &[f32], b: &[f32]) -> f32 {
        let ranks = |v: &[f32]| {
            let mut idx: Vec<usize> = (0..v.len()).collect();
            idx.sort_by(|&i, &j| v[i].total_cmp(&v[j]));
            let mut r = vec![0.0f32; v.len()];
            for (rank, &i) in idx.iter().enumerate() {
                r[i] = rank as f32;
            }
            r
        };
        let (ra, rb) = (ranks(a), ranks(b));
        let n = a.len() as f32;
        let d2: f32 = ra.iter().zip(&rb).map(|(x, y)| (x - y).powi(2)).sum();
        1.0 - 6.0 * d2 / (n * (n * n - 1.0))
    }

    /// A sequence in which only the softness varies (0.0 to 2.0, in a scrambled order) and every frame carries
    /// the same amount of noise, as the frames of one recording do.
    fn noisy_sequence(count: usize, noise: f32) -> (Vec<Image>, Vec<f32>) {
        let softness: Vec<f32> = (0..count)
            .map(|i| ((i * 7) % count) as f32 / (count - 1) as f32 * 2.0)
            .collect();
        let frames = softness
            .iter()
            .enumerate()
            .map(|(i, &s)| with_noise(&blobs(300, 240, (0.0, 0.0), s), noise, i as u32))
            .collect();
        (frames, softness)
    }

    #[test]
    fn noise_does_not_hide_the_order_of_sharpness() {
        let (frames, softness) = noisy_sequence(40, 0.1);
        let reference = reference_of(&blobs(300, 240, (0.0, 0.0), 0.0));
        let quality: Vec<f32> = frames
            .iter()
            .map(|f| reference.align_frame(f).quality)
            .collect();
        let sharpness: Vec<f32> = softness.iter().map(|s| -s).collect();
        let rho = rank_correlation(&quality, &sharpness);
        assert!(rho > 0.98, "rank correlation with the true sharpness {rho}");
    }

    #[test]
    fn noise_barely_raises_the_quality() {
        let sharp = blobs(300, 240, (0.0, 0.0), 0.0);
        let reference = reference_of(&sharp);
        let clean = reference.align_frame(&sharp).quality;
        let noisy = reference.align_frame(&with_noise(&sharp, 0.05, 5)).quality;
        // Noise is not detail: without smoothing this frame would rate three times as high.
        assert!(noisy < clean * 2.6, "{clean} -> {noisy}");
    }

    #[test]
    fn smoothed_gradient_of_a_ramp_is_its_slope() {
        let (w, h) = (80usize, 60usize);
        let luma: Vec<f32> = (0..w * h).map(|i| 0.01 * (i % w) as f32).collect();
        let kernel = smoothing_kernel();
        assert!((kernel.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        let (sum, n) = smoothed_gradient_sum(&luma, (w, h), &kernel, 30..60, 20..40);
        assert_eq!(n, 30 * 20);
        assert!((sum / n as f64 - 0.01).abs() < 1e-5, "{}", sum / n as f64);
        // A box at the edge of the frame is measured too; the smoothing repeats the edge pixels.
        let (_, n) = smoothed_gradient_sum(&luma, (w, h), &kernel, 1..16, 1..16);
        assert_eq!(n, 15 * 15);
        assert_eq!(
            smoothed_gradient_sum(&luma, (w, h), &kernel, 5..5, 1..9).1,
            0
        );
    }

    fn rated(qualities: &[f32]) -> Vec<FrameAlignment> {
        qualities
            .iter()
            .map(|&quality| FrameAlignment {
                shift: (0.0, 0.0),
                rotation: None,
                points: Vec::new(),
                quality,
                difference: 0.0,
            })
            .collect()
    }

    #[test]
    fn frames_are_ranked_best_first_and_ties_keep_frame_order() {
        let results = rated(&[1.0, 4.0, 2.0, 4.0]);
        assert_eq!(rank_by_quality(&results), vec![1, 3, 2, 0]);
    }

    #[test]
    fn limit_by_lowest_quality_keeps_frames_close_to_the_best() {
        let results = rated(&[10.0, 8.0, 7.9, 5.0]);
        assert_eq!(
            limit_frames(&results, LimitMode::LowestQuality(80.0)),
            vec![0, 1]
        );
        assert_eq!(
            limit_frames(&results, LimitMode::LowestQuality(0.0)).len(),
            4
        );
        assert_eq!(
            limit_frames(&results, LimitMode::LowestQuality(100.0)),
            vec![0]
        );
    }

    #[test]
    fn limit_by_percent_and_count_keeps_the_best_frames() {
        let results = rated(&[3.0, 9.0, 1.0, 7.0]);
        assert_eq!(
            limit_frames(&results, LimitMode::BestPercent(50.0)),
            vec![1, 3]
        );
        assert_eq!(
            limit_frames(&results, LimitMode::BestPercent(30.0)),
            vec![1, 3]
        );
        assert_eq!(
            limit_frames(&results, LimitMode::BestCount(3)),
            vec![1, 3, 0]
        );
        assert_eq!(limit_frames(&results, LimitMode::BestCount(99)).len(), 4);
        // Never limits to nothing.
        assert_eq!(limit_frames(&results, LimitMode::BestCount(0)), vec![1]);
        assert!(limit_frames(&[], LimitMode::BestCount(3)).is_empty());
    }

    #[test]
    fn sequence_is_aligned_in_frame_order_with_progress() {
        let reference = reference_of(&blobs(300, 240, (0.0, 0.0), 0.0));
        let mut progress = Vec::new();
        let results = align_sequence::<()>(
            &reference,
            9,
            |i| Ok(blobs(300, 240, (i as f32, 0.0), 0.0)),
            |done| {
                progress.push(done);
                Control::Continue
            },
        )
        .unwrap();
        assert_eq!(results.len(), 9);
        for (i, r) in results.iter().enumerate() {
            assert!(
                (r.shift.0 - i as f32).abs() < 0.2,
                "frame {i}: {:?}",
                r.shift
            );
        }
        assert_eq!(progress.last(), Some(&9));
        assert!(progress.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn sequence_stops_when_cancelled_and_on_read_errors() {
        let reference = reference_of(&blobs(300, 240, (0.0, 0.0), 0.0));
        let frame = blobs(300, 240, (0.0, 0.0), 0.0);
        let cancelled =
            align_sequence::<()>(&reference, 50, |_| Ok(frame.clone()), |_| Control::Cancel);
        assert_eq!(cancelled.err(), Some(AlignError::Cancelled));
        let failed = align_sequence(
            &reference,
            5,
            |i| {
                if i == 2 {
                    Err("broken")
                } else {
                    Ok(frame.clone())
                }
            },
            |_| Control::Continue,
        );
        assert_eq!(failed.err(), Some(AlignError::Read("broken")));
    }

    #[test]
    fn align_sequence_is_identical_to_registering_frame_by_frame_on_any_number_of_threads() {
        let reference = reference_of(&blobs(200, 160, (0.0, 0.0), 0.0));
        let frames: Vec<Image> = (0..19)
            .map(|i| {
                blobs(
                    200,
                    160,
                    ((i % 5) as f32 * 0.7 - 1.0, (i % 3) as f32 * 0.9),
                    0.1 * (i % 4) as f32,
                )
            })
            .collect();
        let expected: Vec<FrameAlignment> =
            frames.iter().map(|f| reference.align_frame(f)).collect();
        for threads in [1, 2, 3, 8] {
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .unwrap();
            let mut progress = Vec::new();
            let results = pool
                .install(|| {
                    align_sequence::<()>(
                        &reference,
                        frames.len() as u32,
                        |i| Ok(frames[i as usize].clone()),
                        |done| {
                            progress.push(done);
                            Control::Continue
                        },
                    )
                })
                .unwrap();
            assert_eq!(results, expected, "{threads} threads");
            assert_eq!(
                progress,
                (1..=19).collect::<Vec<u32>>(),
                "{threads} threads"
            );
        }
    }

    /// A pool wide enough that the whole sequence would fit in one batch of frames.
    fn wide_pool() -> rayon::ThreadPool {
        rayon::ThreadPoolBuilder::new()
            .num_threads(8)
            .build()
            .unwrap()
    }

    #[test]
    fn progress_is_reported_for_every_frame_even_when_few_frames_run() {
        let reference = reference_of(&blobs(300, 240, (0.0, 0.0), 0.0));
        let mut progress = Vec::new();
        wide_pool().install(|| {
            align_sequence::<()>(
                &reference,
                6,
                |i| Ok(blobs(300, 240, (i as f32, 0.0), 0.0)),
                |done| {
                    progress.push(done);
                    Control::Continue
                },
            )
            .unwrap()
        });
        assert_eq!(progress, vec![1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn cancel_after_the_first_report_reads_no_more_than_two_batches() {
        let reference = reference_of(&blobs(300, 240, (0.0, 0.0), 0.0));
        let frame = blobs(300, 240, (0.0, 0.0), 0.0);
        let mut reads = 0;
        let result = wide_pool().install(|| {
            align_sequence::<()>(
                &reference,
                100,
                |_| {
                    reads += 1;
                    Ok(frame.clone())
                },
                |_| Control::Cancel,
            )
        });
        assert_eq!(result.err(), Some(AlignError::Cancelled));
        // The batch that was worked on and the one read next, 8 frames each, of 100.
        assert!(reads <= 16, "{reads} frames were read");
    }

    #[test]
    fn points_stay_inside_the_region_of_interest() {
        let frame = blobs(360, 240, (0.0, 0.0), 0.0);
        let roi = Roi {
            x: 40,
            y: 30,
            width: 150,
            height: 120,
        };
        let params = PointParams {
            roi: Some(roi),
            ..PointParams::default()
        };
        let points = find_alignpoints(&frame, &params);
        assert!(points.len() >= 4, "{} points", points.len());
        for p in &points {
            // The edge distance counts from the edges of the region.
            assert!(p.x >= roi.x + params.edge_distance, "{p:?}");
            assert!(p.x < roi.x + roi.width - params.edge_distance, "{p:?}");
            assert!(p.y >= roi.y + params.edge_distance, "{p:?}");
            assert!(p.y < roi.y + roi.height - params.edge_distance, "{p:?}");
        }
    }

    #[test]
    fn region_of_interest_is_clamped_to_the_frame() {
        let roi = Roi {
            x: 200,
            y: 100,
            width: 1000,
            height: 1000,
        };
        assert_eq!(
            roi.clamp(300, 240),
            Some(Roi {
                x: 200,
                y: 100,
                width: 100,
                height: 140
            })
        );
        assert_eq!(Roi { x: 300, ..roi }.clamp(300, 240), None);

        let frame = blobs(300, 240, (0.0, 0.0), 0.0);
        let outside = PointParams {
            roi: Some(Roi { x: 300, ..roi }),
            ..PointParams::default()
        };
        assert!(find_alignpoints(&frame, &outside).is_empty());
        // Smaller than twice the edge distance: no room for a point.
        let tiny = PointParams {
            roi: Some(Roi {
                x: 100,
                y: 100,
                width: 39,
                height: 100,
            }),
            ..PointParams::default()
        };
        assert!(find_alignpoints(&frame, &tiny).is_empty());
    }

    #[test]
    fn points_keep_the_movement_range_between_their_boxes() {
        let frame = blobs(300, 240, (0.0, 0.0), 0.0);
        let params = PointParams {
            max_movement: 15,
            ..PointParams::default()
        };
        let points = find_alignpoints(&frame, &params);
        assert!(points.len() > 5);
        for (i, a) in points.iter().enumerate() {
            for b in &points[i + 1..] {
                assert!(
                    a.x.abs_diff(b.x).max(a.y.abs_diff(b.y)) >= 45,
                    "{a:?} {b:?}"
                );
            }
        }
    }

    /// The picture left of `split` moved by `shift`, the rest stayed.
    fn partly_moved(width: u32, height: u32, shift: (f32, f32), split: usize) -> Image {
        let moved = blobs(width, height, shift, 0.0);
        let mut img = blobs(width, height, (0.0, 0.0), 0.0);
        for y in 0..height as usize {
            let row = y * width as usize;
            img.data[row..row + split].copy_from_slice(&moved.data[row..row + split]);
        }
        img
    }

    #[test]
    fn drift_is_measured_inside_the_region_of_interest() {
        let still = blobs(360, 240, (0.0, 0.0), 0.0);
        let roi = Roi {
            x: 0,
            y: 0,
            width: 150,
            height: 240,
        };
        let points = find_alignpoints(
            &still,
            &PointParams {
                roi: Some(roi),
                ..PointParams::default()
            },
        );
        assert!(points.len() >= 5, "{} points", points.len());
        let reference = Reference::with_roi(&still, &points, &AlignParams::default(), Some(roi));
        // Left of x = 170 the picture moved by (10, 4); the larger part to the right stayed. Over
        // the whole frame that part wins and the points would be looked for 10 px away, beyond the
        // 5 px they may move.
        let result = reference.align_frame(&partly_moved(360, 240, (10.0, 4.0), 170));
        assert!((result.shift.0 - 10.0).abs() < 0.3, "{:?}", result.shift);
        assert!((result.shift.1 - 4.0).abs() < 0.3, "{:?}", result.shift);
        let tracked = result.points.iter().flatten().count();
        assert!(tracked * 2 > result.points.len(), "tracked {tracked}");
    }

    /// `blobs` turned clockwise on the screen by `degrees` about `centre`: a feature at `q` of the unturned picture shows at
    /// `R(degrees) * q` (relative to `centre`).
    fn turned(width: u32, height: u32, degrees: f32, centre: (f32, f32)) -> Image {
        let (sin, cos) = degrees.to_radians().sin_cos();
        blobs_mapped(
            width,
            height,
            |x, y| {
                let (u, v) = (x - centre.0, y - centre.1);
                (centre.0 + cos * u + sin * v, centre.1 - sin * u + cos * v)
            },
            0.0,
        )
    }

    fn tracked(result: &FrameAlignment) -> usize {
        result
            .points
            .iter()
            .flatten()
            .filter(|m| !m.at_limit)
            .count()
    }

    #[test]
    fn estimate_rotation_follows_a_turn_beyond_the_point_search_range() {
        let (w, h) = (360, 240);
        let still = blobs(w, h, (0.0, 0.0), 0.0);
        let points = find_alignpoints(&still, &PointParams::default());
        assert!(points.len() > 20, "{} points", points.len());
        let reference = |estimate_rotation| {
            Reference::new(
                &still,
                &points,
                &AlignParams {
                    estimate_rotation,
                    ..AlignParams::default()
                },
            )
        };
        // Points 150 px from the middle move by 3 degrees * 150 px = 7.8 px, more than the 5 px they may search.
        let frame = turned(w, h, 3.0, (180.0, 120.0));
        let off = reference(false).align_frame(&frame);
        let on = reference(true).align_frame(&frame);

        assert_eq!(off.rotation, None);
        assert!(on.rotation.is_some(), "no rotation was estimated");
        let rotation = on.rotation.expect("checked above");
        assert!(
            (rotation.angle.to_degrees() - 3.0).abs() < 0.1,
            "{} degrees",
            rotation.angle.to_degrees()
        );
        assert!(
            tracked(&on) * 10 > points.len() * 9,
            "tracked {} of {}",
            tracked(&on),
            points.len()
        );
        assert!(
            tracked(&on) > tracked(&off),
            "{} vs {}",
            tracked(&on),
            tracked(&off)
        );
        // What is left over once the turn is accounted for is distortion; there is none here, only the turned boxes of the
        // points match a little less well.
        assert!(on.difference < 0.8, "difference {}", on.difference);
        // The model gives every point its movement: 3 degrees about the pivot.
        let p = points[0];
        let (mx, my) = on.model_shift(p.x as f32, p.y as f32);
        let found = on.points[0].expect("first point tracked");
        assert!(
            (mx - found.dx).abs() < 0.4 && (my - found.dy).abs() < 0.4,
            "{mx},{my} vs {found:?}"
        );
    }

    #[test]
    fn estimate_rotation_finds_no_turn_in_a_frame_that_only_moved() {
        let (w, h) = (360, 240);
        let still = blobs(w, h, (0.0, 0.0), 0.0);
        let points = find_alignpoints(&still, &PointParams::default());
        let reference = Reference::new(
            &still,
            &points,
            &AlignParams {
                estimate_rotation: true,
                ..AlignParams::default()
            },
        );
        let result = reference.align_frame(&blobs(w, h, (3.0, -2.0), 0.0));
        assert!(result.rotation.is_some(), "no rotation was estimated");
        let rotation = result.rotation.expect("checked above");
        assert!(
            rotation.angle.to_degrees().abs() < 0.05,
            "{} degrees",
            rotation.angle.to_degrees()
        );
        // The frame as a whole moved by the shift, at the pivot as everywhere.
        assert!(
            (result.shift.0 - 3.0).abs() < 0.2 && (result.shift.1 + 2.0).abs() < 0.2,
            "{:?}",
            result.shift
        );
    }

    #[test]
    fn a_turn_stays_unknown_without_estimate_rotation_and_with_too_few_points() {
        let (w, h) = (360, 240);
        let still = blobs(w, h, (0.0, 0.0), 0.0);
        let points = find_alignpoints(&still, &PointParams::default());
        let params = AlignParams {
            estimate_rotation: true,
            ..AlignParams::default()
        };
        let frame = turned(w, h, 1.0, (180.0, 120.0));
        let two = Reference::new(&still, &points[..2], &params).align_frame(&frame);
        assert_eq!(two.rotation, None);
        let off = Reference::new(&still, &points, &AlignParams::default()).align_frame(&frame);
        assert_eq!(off.rotation, None);
    }

    #[test]
    fn drift_is_measured_inside_the_scan_frame() {
        let still = blobs(360, 240, (0.0, 0.0), 0.0);
        let left = Roi {
            x: 0,
            y: 0,
            width: 110,
            height: 240,
        };
        // The points are placed in the left part, but the reference knows nothing of a region: only the scan frame tells it where
        // to look for the drift.
        let points = find_alignpoints(
            &still,
            &PointParams {
                roi: Some(left),
                ..PointParams::default()
            },
        );
        assert!(points.len() >= 5, "{} points", points.len());
        let reference = Reference::new(
            &still,
            &points,
            &AlignParams {
                scan_frame: Some(left),
                ..AlignParams::default()
            },
        );
        let result = reference.align_frame(&partly_moved(360, 240, (10.0, 4.0), 120));
        assert!((result.shift.0 - 10.0).abs() < 0.3, "{:?}", result.shift);
        assert!((result.shift.1 - 4.0).abs() < 0.3, "{:?}", result.shift);
        let tracked = result.points.iter().flatten().count();
        assert!(tracked * 2 > result.points.len(), "tracked {tracked}");
    }

    /// The planet of [`planet`] and a bright moon that stays where it is.
    fn planet_and_moon(shift: (f32, f32)) -> Image {
        let mut img = planet(shift);
        let (width, height) = (img.width as usize, img.height as usize);
        for y in 0..height {
            for x in 0..width {
                if (x as f32 - 335.0).hypot(y as f32 - 70.0) < 35.0 {
                    img.data[y * width + x] = 0.9;
                }
            }
        }
        img
    }

    #[test]
    fn centre_of_gravity_counts_only_the_scan_frame() {
        let truth = (30.0, 12.0);
        let scan = Roi {
            x: 60,
            y: 70,
            width: 210,
            height: 200,
        };
        let frame = planet_and_moon((0.0, 0.0));
        let points = find_alignpoints(
            &frame,
            &PointParams {
                roi: Some(scan),
                ..PointParams::default()
            },
        );
        assert!(!points.is_empty());
        let reference_with = |scan_frame| {
            Reference::new(
                &frame,
                &points,
                &AlignParams {
                    centre_of_gravity: Some(20.0),
                    scan_frame,
                    ..AlignParams::default()
                },
            )
        };
        let moved = planet_and_moon(truth);
        // The moon does not move, so the centre of everything is pulled back towards the reference.
        let whole = reference_with(None).align_frame(&moved);
        assert!((whole.shift.0 - truth.0).abs() > 1.0, "{:?}", whole.shift);
        let scanned = reference_with(Some(scan)).align_frame(&moved);
        assert!(
            (scanned.shift.0 - truth.0).abs() < 0.3,
            "{:?}",
            scanned.shift
        );
        assert!(
            (scanned.shift.1 - truth.1).abs() < 0.3,
            "{:?}",
            scanned.shift
        );
    }

    #[test]
    fn points_inside_keeps_the_points_in_the_rectangle() {
        let at = |x, y| AlignPoint {
            x,
            y,
            strength: 1.0,
        };
        let region = Roi {
            x: 10,
            y: 20,
            width: 30,
            height: 40,
        };
        let points = [
            at(10, 20),
            at(39, 59),
            at(40, 30),
            at(25, 60),
            at(9, 30),
            at(25, 40),
        ];
        let inside = points_inside(&points, region);
        // The left and top edge belong to the region, the right and bottom edge do not; the order stays.
        assert_eq!(inside, vec![at(10, 20), at(39, 59), at(25, 40)]);
    }

    #[test]
    fn frame_quality_is_the_mean_of_its_point_qualities() {
        let frame = blobs(300, 240, (0.0, 0.0), 0.0);
        let result = reference_of(&frame).align_frame(&frame);
        let qualities: Vec<f32> = result.points.iter().flatten().map(|m| m.quality).collect();
        assert!(!qualities.is_empty() && qualities.iter().all(|&q| q > 0.0));
        let mean = qualities.iter().sum::<f32>() / qualities.len() as f32;
        assert!(
            (result.quality - mean).abs() < mean * 1e-4,
            "{} vs {mean}",
            result.quality
        );
    }

    /// A frame with a given quality whose points have the given qualities (`None`: not tracked).
    fn with_points(quality: f32, points: &[Option<f32>]) -> FrameAlignment {
        FrameAlignment {
            shift: (0.0, 0.0),
            rotation: None,
            points: points
                .iter()
                .map(|q| {
                    q.map(|quality| PointShift {
                        dx: 0.0,
                        dy: 0.0,
                        score: 1.0,
                        at_limit: false,
                        quality,
                    })
                })
                .collect(),
            quality,
            difference: 0.0,
        }
    }

    fn per_point_fixture() -> Vec<FrameAlignment> {
        vec![
            with_points(5.0, &[Some(1.0), Some(9.0)]),
            with_points(3.5, &[Some(5.0), Some(2.0)]),
            with_points(7.0, &[Some(7.0), None]),
            with_points(5.5, &[Some(3.0), Some(8.0)]),
        ]
    }

    #[test]
    fn every_point_keeps_the_frames_where_it_is_sharpest() {
        let results = per_point_fixture();
        // Point 0: frames 2 (7), 1 (5), 3 (3), 0 (1). Point 1: frames 0 (9), 3 (8), 1 (2); frame 2
        // did not track it.
        assert_eq!(
            best_frames_per_point(&results, 2),
            vec![vec![2, 1], vec![0, 3]]
        );
        assert_eq!(
            best_frames_per_point(&results, 9),
            vec![vec![2, 1, 3, 0], vec![0, 3, 1]]
        );
        // At least one frame per point.
        assert_eq!(best_frames_per_point(&results, 0), vec![vec![2], vec![0]]);
    }

    #[test]
    fn limit_by_frames_per_point_keeps_the_union_ordered_by_frame_quality() {
        let results = per_point_fixture();
        assert_eq!(
            limit_frames(&results, LimitMode::FramesPerPoint(2)),
            vec![2, 3, 0, 1]
        );
        // One frame per point: frame 2 for point 0 and frame 0 for point 1.
        assert_eq!(
            limit_frames(&results, LimitMode::FramesPerPoint(1)),
            vec![2, 0]
        );
    }

    #[test]
    fn limit_by_frames_per_point_without_tracked_points_keeps_the_best_frame() {
        let results = vec![with_points(1.0, &[None]), with_points(2.0, &[None])];
        assert_eq!(
            best_frames_per_point(&results, 3),
            vec![Vec::<usize>::new()]
        );
        assert_eq!(
            limit_frames(&results, LimitMode::FramesPerPoint(3)),
            vec![1]
        );
        assert!(limit_frames(&[], LimitMode::FramesPerPoint(3)).is_empty());
    }
}
