//! Study of the frame quality measure (PLANETS-23, `docs/quality-measure.md`). Not a regression test: it compares candidate
//! measures on whole recordings and prints the numbers of the study. Run it by hand:
//!
//! ```text
//! PLANETS_STUDY_OUT=/some/dir cargo test -p planets-io --release --test quality_study -- --ignored --nocapture
//! ```
//!
//! The recordings are looked for in `re-local/`; a long recording outside the repository is named by `PLANETS_STUDY_LONG`.
//! What a recording lacks is skipped. The contact sheets and stacks go to `PLANETS_STUDY_OUT` (default: the temp folder).

use planets_core::{
    Image,
    align::{
        AlignParams, FrameAlignment, PointParams, Reference, apply_threshold, default_threshold,
        find_alignpoints,
    },
    stack::{StackParams, Stacker, psnr},
};
use planets_io::recording::Recording;
use std::path::PathBuf;
mod common;
use common::{Lcg, degrade, gauss};

// ---------------------------------------------------------------------------------------------------------------------
// Filters

fn labels() -> Vec<String> {
    let mut v: Vec<String> = FIXED.iter().map(|s| (*s).to_string()).collect();
    v.extend(SWEEP.iter().map(|s| format!("|grad| of smoothed s={s}")));
    v.push("noise-corrected grad".to_string());
    v.push("noise-corrected s=0.7".to_string());
    v
}

/// The planes a frame is measured on.
struct Planes {
    w: usize,
    h: usize,
    luma: Vec<f32>,
    b1: Vec<f32>,
    dog: Vec<f32>,
    sweep: Vec<Vec<f32>>,
    mean: f32,
    /// Mean of the squared gradient that sensor noise alone would give (from the median over the frame).
    noise_floor: f32,
    noise_floor_smooth: f32,
}

impl Planes {
    fn new(frame: &Image) -> Self {
        let luma = frame.to_luma();
        let (w, h) = (luma.width as usize, luma.height as usize);
        let b1 = gauss(&luma.data, w, h, 1.0);
        let b3 = gauss(&luma.data, w, h, 3.0);
        let dog = b1.iter().zip(&b3).map(|(a, b)| a - b).collect();
        let sweep: Vec<Vec<f32>> = SWEEP.iter().map(|&s| gauss(&luma.data, w, h, s)).collect();
        let mean = luma.data.iter().sum::<f32>() / luma.data.len() as f32;
        let floor = |plane: &[f32]| {
            let mut g2: Vec<f32> = Vec::new();
            for y in (1..h - 1).step_by(2) {
                for x in (1..w - 1).step_by(2) {
                    let (gx, gy) = grad(plane, w, x, y);
                    g2.push(gx * gx + gy * gy);
                }
            }
            let mid = g2.len() / 2;
            let median = *g2.select_nth_unstable_by(mid, f32::total_cmp).1;
            // |g|^2 of white noise is sigma^2 * chi-square(2): mean 2 s^2, median 2 ln 2 s^2.
            median * 2.0 / (2.0 * std::f32::consts::LN_2)
        };
        let noise_floor = floor(&luma.data);
        let noise_floor_smooth = floor(&sweep[1]);
        Self {
            w,
            h,
            luma: luma.data,
            b1,
            dog,
            sweep,
            mean,
            noise_floor,
            noise_floor_smooth,
        }
    }
}

fn grad(p: &[f32], w: usize, x: usize, y: usize) -> (f32, f32) {
    (
        (p[y * w + x + 1] - p[y * w + x - 1]) / 2.0,
        (p[(y + 1) * w + x] - p[(y - 1) * w + x]) / 2.0,
    )
}

fn laplace(p: &[f32], w: usize, x: usize, y: usize) -> f32 {
    p[y * w + x + 1] + p[y * w + x - 1] + p[(y + 1) * w + x] + p[(y - 1) * w + x]
        - 4.0 * p[y * w + x]
}

// ---------------------------------------------------------------------------------------------------------------------
// Candidate measures, each per alignpoint box and averaged over the tracked points

/// Prefilter widths of the sweep over `|grad| of smoothed` (the fourth fixed measure uses 1.0).
const SWEEP: [f32; 5] = [0.5, 0.7, 1.4, 2.0, 3.0];

const FIXED: [&str; 8] = [
    "current: mean |grad|",
    "Laplacian variance",
    "gradient energy",
    "|grad| of smoothed",
    "local contrast (std)",
    "band-pass DoG(1,3)",
    "LoG variance (s=1)",
    "energy of smoothed",
];

/// All candidate measures of one frame: the mean over the tracked points of the measure of the box.
fn measures(p: &Planes, reference: &Reference, a: &FrameAlignment, box_size: usize) -> Vec<f64> {
    let half = (box_size / 2) as isize;
    let (w, h) = (p.w as isize, p.h as isize);
    let nm = FIXED.len() + SWEEP.len() + 2;
    let mut total = vec![0.0f64; nm];
    let mut count = 0u32;
    for (pt, m) in reference.points().iter().zip(&a.points) {
        let Some(m) = m else { continue };
        let cx = pt.x as isize + m.dx.round() as isize;
        let cy = pt.y as isize + m.dy.round() as isize;
        let mut acc = vec![0.0f64; nm];
        let (mut sum, mut sum_sq, mut n) = (0.0f64, 0.0f64, 0u64);
        for y in (cy - half).max(1)..(cy + half).min(h - 1) {
            for x in (cx - half).max(1)..(cx + half).min(w - 1) {
                let (x, y) = (x as usize, y as usize);
                let (gx, gy) = grad(&p.luma, p.w, x, y);
                let (sx, sy) = grad(&p.b1, p.w, x, y);
                let lap = laplace(&p.luma, p.w, x, y);
                let log = laplace(&p.b1, p.w, x, y);
                let v = f64::from(p.luma[y * p.w + x]);
                acc[0] += f64::from(gx.hypot(gy));
                acc[1] += f64::from(lap * lap);
                acc[2] += f64::from(gx * gx + gy * gy);
                acc[3] += f64::from(sx.hypot(sy));
                acc[5] += f64::from(p.dog[y * p.w + x].abs());
                acc[6] += f64::from(log * log);
                acc[7] += f64::from(sx * sx + sy * sy);
                acc[13] += f64::from(gx * gx + gy * gy);
                let (ux, uy) = grad(&p.sweep[1], p.w, x, y);
                acc[14] += f64::from(ux * ux + uy * uy);
                for (j, plane) in p.sweep.iter().enumerate() {
                    let (ux, uy) = grad(plane, p.w, x, y);
                    acc[8 + j] += f64::from(ux.hypot(uy));
                }
                sum += v;
                sum_sq += v * v;
                n += 1;
            }
        }
        if n == 0 || p.mean <= 0.0 {
            continue;
        }
        let nf = n as f64;
        let mean = f64::from(p.mean);
        acc[4] = ((sum_sq / nf - (sum / nf).powi(2)).max(0.0)).sqrt();
        // Exposure independence: first-order measures divide by the frame mean, second-order ones by its square.
        let scale = [1.0, 2.0, 2.0, 1.0, 1.0, 1.0, 2.0, 2.0];
        acc[13] = (acc[13] / nf - f64::from(p.noise_floor)).max(0.0).sqrt() * nf;
        acc[14] = (acc[14] / nf - f64::from(p.noise_floor_smooth))
            .max(0.0)
            .sqrt()
            * nf;
        for k in 0..nm {
            let scale = scale.get(k).copied().unwrap_or(1.0);
            let value = if matches!(k, 4) { acc[k] } else { acc[k] / nf };
            total[k] += value / mean.powf(scale);
        }
        count += 1;
    }
    total
        .into_iter()
        .map(|t| {
            if count == 0 {
                0.0
            } else {
                t / f64::from(count)
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------------------------------
// Ground truth and stack sharpness

/// Bounding box of the alignpoints, widened by the box size.
fn bbox(reference: &Reference, box_size: u32, w: usize, h: usize) -> (usize, usize, usize, usize) {
    let pts = reference.points();
    let m = box_size as usize;
    let x0 = pts
        .iter()
        .map(|p| p.x as usize)
        .min()
        .unwrap_or(0)
        .saturating_sub(m);
    let y0 = pts
        .iter()
        .map(|p| p.y as usize)
        .min()
        .unwrap_or(0)
        .saturating_sub(m);
    let x1 = (pts.iter().map(|p| p.x as usize).max().unwrap_or(w) + m).min(w);
    let y1 = (pts.iter().map(|p| p.y as usize).max().unwrap_or(h) + m).min(h);
    (x0, y0, x1, y1)
}

/// Band image DoG(1.5, 5) of the luma of an image: the band the oracle compares in.
fn band(img: &Image) -> Vec<f32> {
    let l = img.to_luma();
    let (w, h) = (l.width as usize, l.height as usize);
    let a = gauss(&l.data, w, h, 1.5);
    let b = gauss(&l.data, w, h, 5.0);
    a.iter().zip(&b).map(|(a, b)| a - b).collect()
}

fn in_box(v: &[f32], w: usize, bb: (usize, usize, usize, usize)) -> Vec<f32> {
    (bb.1..bb.3)
        .flat_map(|y| v[y * w + bb.0..y * w + bb.2].iter().copied())
        .collect()
}

/// Oracle per-frame sharpness: how strongly the frame (moved onto the reference) shows the band structure of the mean of
/// all frames. It is the regression slope of the frame's band onto the mean's band, so uncorrelated noise does not add to it
/// (a plain band energy would reward noise).
fn transfer(warped: &Image, mean_band: &[f32], bb: (usize, usize, usize, usize)) -> f64 {
    let w = warped.width as usize;
    let f = in_box(&band(warped), w, bb);
    let dot: f64 = f
        .iter()
        .zip(mean_band)
        .map(|(&a, &b)| f64::from(a) * f64::from(b))
        .sum();
    let norm: f64 = mean_band.iter().map(|&b| f64::from(b).powi(2)).sum();
    dot / norm
}

/// Sharpness of a stack, two ways: the mean gradient of the smoothed luma and the RMS of the band, both over the mean
/// brightness of the box.
fn stack_sharpness(stack: &Image, bb: (usize, usize, usize, usize)) -> (f64, f64) {
    let l = stack.to_luma();
    let (w, h) = (l.width as usize, l.height as usize);
    let sm = gauss(&l.data, w, h, 1.5);
    let mut g = 0.0f64;
    let mut n = 0u64;
    for y in bb.1.max(1)..bb.3.min(h - 1) {
        for x in bb.0.max(1)..bb.2.min(w - 1) {
            let (gx, gy) = grad(&sm, w, x, y);
            g += f64::from(gx.hypot(gy));
            n += 1;
        }
    }
    let mean = f64::from(in_box(&l.data, w, bb).iter().sum::<f32>())
        / ((bb.2 - bb.0) * (bb.3 - bb.1)) as f64;
    let band = in_box(&band(stack), w, bb);
    let rms = (band.iter().map(|&v| f64::from(v).powi(2)).sum::<f64>() / band.len() as f64).sqrt();
    (g / n as f64 / mean, rms / mean)
}

fn spearman(a: &[f64], b: &[f64]) -> f64 {
    let rank = |v: &[f64]| {
        let mut idx: Vec<usize> = (0..v.len()).collect();
        idx.sort_by(|&i, &j| v[i].total_cmp(&v[j]));
        let mut r = vec![0.0; v.len()];
        for (pos, &i) in idx.iter().enumerate() {
            r[i] = pos as f64;
        }
        r
    };
    let (ra, rb) = (rank(a), rank(b));
    let n = a.len() as f64;
    let ma = ra.iter().sum::<f64>() / n;
    let mb = rb.iter().sum::<f64>() / n;
    let cov: f64 = ra.iter().zip(&rb).map(|(x, y)| (x - ma) * (y - mb)).sum();
    let va: f64 = ra.iter().map(|x| (x - ma).powi(2)).sum();
    let vb: f64 = rb.iter().map(|y| (y - mb).powi(2)).sum();
    cov / (va * vb).sqrt()
}

fn top(values: &[f64], count: usize) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..values.len()).collect();
    idx.sort_by(|&i, &j| values[j].total_cmp(&values[i]));
    idx.truncate(count);
    idx
}

// ---------------------------------------------------------------------------------------------------------------------
// Output

fn out_dir() -> PathBuf {
    let dir = std::env::var_os("PLANETS_STUDY_OUT")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn save_png(img: &Image, name: &str, gain: f32) {
    let mut rgba = img.to_rgba8();
    if gain != 1.0 {
        for (k, c) in rgba.iter_mut().enumerate() {
            if k % 4 != 3 {
                *c = (f32::from(*c) * gain).min(255.0) as u8;
            }
        }
    }
    let buf = image::RgbaImage::from_raw(img.width, img.height, rgba).unwrap();
    buf.save(out_dir().join(format!("{name}.png"))).unwrap();
}

fn crop(img: &Image, bb: (usize, usize, usize, usize)) -> Image {
    let (w, ch) = (img.width as usize, usize::from(img.channels));
    let mut out = Image::new((bb.2 - bb.0) as u32, (bb.3 - bb.1) as u32, img.channels);
    let mut k = 0;
    for y in bb.1..bb.3 {
        for v in &img.data[(y * w + bb.0) * ch..(y * w + bb.2) * ch] {
            out.data[k] = *v;
            k += 1;
        }
    }
    out
}

/// Frames side by side, left to right.
fn sheet(frames: &[Image]) -> Image {
    let h = frames.iter().map(|f| f.height).max().unwrap();
    let w: u32 = frames.iter().map(|f| f.width).sum();
    let mut out = Image::new(w, h, 3);
    let mut x0 = 0usize;
    for f in frames {
        for y in 0..f.height as usize {
            for x in 0..f.width as usize {
                for c in 0..3 {
                    out.data[(y * w as usize + x0 + x) * 3 + c] =
                        f.data[(y * f.width as usize + x) * usize::from(f.channels)
                            + c.min(usize::from(f.channels) - 1)];
                }
            }
        }
        x0 += f.width as usize;
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// The study of one recording

fn stack_rows(a: &Image, b: &Image) -> Image {
    let mut out = Image::new(a.width.max(b.width), a.height + b.height, 3);
    out.data[..a.data.len()].copy_from_slice(&a.data);
    // `a` and `b` have the same width, so the rows simply follow each other.
    out.data[a.data.len()..a.data.len() + b.data.len()].copy_from_slice(&b.data);
    out
}

fn study(name: &str, rec: &mut Recording, fractions: &[f64], sheet_gain: f32) {
    let t0 = std::time::Instant::now();
    let info = rec.info();
    let n = info.frame_count as usize;
    let first = rec.read_frame(0).unwrap();
    let candidates = find_alignpoints(&first, &PointParams::default());
    let points = apply_threshold(&candidates, default_threshold(candidates.len()));
    let align_params = AlignParams::default();
    let reference = Reference::new(&first, points, &align_params);
    let (w, h) = (first.width as usize, first.height as usize);
    let box_size = align_params.box_size;
    let bb = bbox(&reference, box_size, w, h);
    eprintln!(
        "\n=== {name}: {n} frames {}x{} {}, {} candidates, {} alignpoints, box {bb:?}",
        w,
        h,
        info.color,
        candidates.len(),
        reference.points().len()
    );

    // Pass 1: alignment, candidate measures and the mean of all frames.
    let mut stacker = Stacker::new(&reference, &first, StackParams::default());
    let mut alignments: Vec<FrameAlignment> = Vec::with_capacity(n);
    let mut values: Vec<Vec<f64>> = Vec::with_capacity(n);
    const BATCH: usize = 12;
    for start in (0..n).step_by(BATCH) {
        let frames: Vec<Image> = (start..(start + BATCH).min(n))
            .map(|i| rec.read_frame(i as u32).unwrap())
            .collect();
        let aligned: Vec<FrameAlignment> =
            frames.iter().map(|f| reference.align_frame(f)).collect();
        for (f, a) in frames.iter().zip(&aligned) {
            values.push(measures(&Planes::new(f), &reference, a, box_size as usize));
        }
        let batch: Vec<(&Image, &FrameAlignment)> = frames.iter().zip(&aligned).collect();
        stacker.add_aligned(&batch);
        alignments.extend(aligned);
    }
    let mean_stack = stacker.finish();
    let tracked: Vec<usize> = alignments
        .iter()
        .map(|a| a.points.iter().flatten().count())
        .collect();
    eprintln!(
        "pass 1 done in {:.0?}; tracked points per frame: min {} max {} of {}",
        t0.elapsed(),
        tracked.iter().min().unwrap(),
        tracked.iter().max().unwrap(),
        reference.points().len()
    );
    let current_from_core: Vec<f64> = alignments.iter().map(|a| f64::from(a.quality)).collect();

    // Pass 2: the oracle per frame (transfer onto the mean).
    let mean_band = in_box(&band(&mean_stack), w, bb);
    let warper = Stacker::new(&reference, &first, StackParams::default());
    let mut truth = Vec::with_capacity(n);
    for (i, alignment) in alignments.iter().enumerate() {
        let f = rec.read_frame(i as u32).unwrap();
        let warped = warper.warp(&f, alignment).unwrap();
        truth.push(transfer(&warped, &mean_band, bb));
    }
    eprintln!("pass 2 done in {:.0?}", t0.elapsed());

    // Per-frame comparison with the oracle.
    let column = |k: usize| values.iter().map(|v| v[k]).collect::<Vec<f64>>();
    if n <= 12 {
        eprintln!("per frame: old measure, smoothed s=1, smoothed s=0.5, DoG, oracle");
        for i in 0..n {
            eprintln!(
                "  frame {:>2}: {:.4} {:.4} {:.4} {:.4} {:.4}",
                i + 1,
                values[i][0],
                values[i][3],
                values[i][8],
                values[i][5],
                truth[i]
            );
        }
    }
    let k10 = (n / 10).max(3);
    eprintln!(
        "\nper-frame: Spearman against the oracle, and how many of the oracle's best {k10} frames the measure's best {k10} contain"
    );
    let truth_top = top(&truth, k10);
    eprintln!("{:<26} {:>9} {:>11}", "measure", "Spearman", "top-overlap");
    eprintln!(
        "{:<26} {:>9.3} {:>8}/{k10}   (rate_points in core, same as row 1)",
        "core quality",
        spearman(&current_from_core, &truth),
        top(&current_from_core, k10)
            .iter()
            .filter(|i| truth_top.contains(i))
            .count()
    );
    for (k, label) in labels().iter().enumerate() {
        let col = column(k);
        eprintln!(
            "{label:<26} {:>9.3} {:>8}/{k10}",
            spearman(&col, &truth),
            top(&col, k10)
                .iter()
                .filter(|i| truth_top.contains(i))
                .count()
        );
    }
    eprintln!("spearman between measures and the current one:");
    for (k, label) in labels().iter().enumerate() {
        eprintln!("  {label:<26} {:>6.3}", spearman(&column(k), &column(0)));
    }

    // Pass 3: stacks of the best frames per measure, and the references (oracle, worst, all).
    for &fraction in fractions {
        let count = ((n as f64 * fraction).ceil() as usize).max(1);
        let mut selections: Vec<(String, Vec<usize>)> = labels()
            .iter()
            .enumerate()
            .map(|(k, l)| (l.clone(), top(&column(k), count)))
            .collect();
        selections.push(("ORACLE (transfer)".into(), top(&truth, count)));
        selections.push((
            "worst by oracle".into(),
            top(&truth.iter().map(|v| -v).collect::<Vec<_>>(), count),
        ));
        selections.push(("every frame".into(), (0..n).collect()));
        let mut stackers: Vec<Stacker> = selections
            .iter()
            .map(|_| Stacker::new(&reference, &first, StackParams::default()))
            .collect();
        for start in (0..n).step_by(BATCH) {
            let frames: Vec<Image> = (start..(start + BATCH).min(n))
                .map(|i| rec.read_frame(i as u32).unwrap())
                .collect();
            for (s, (_, sel)) in stackers.iter_mut().zip(&selections) {
                let batch: Vec<(&Image, &FrameAlignment)> = frames
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| sel.contains(&(start + j)))
                    .map(|(j, f)| (f, &alignments[start + j]))
                    .collect();
                s.add_aligned(&batch);
            }
        }
        let stacks: Vec<Image> = stackers.into_iter().map(Stacker::finish).collect();
        let oracle = &stacks[labels().len()];
        eprintln!(
            "\nstack of the best {count} frames ({:.0} %), sharpness = grad of smoothed / band RMS, PSNR against the oracle's stack",
            fraction * 100.0
        );
        eprintln!(
            "{:<26} {:>9} {:>9} {:>10}",
            "selection", "grad", "band", "PSNR dB"
        );
        for ((label, _), stack) in selections.iter().zip(&stacks) {
            let (g, b) = stack_sharpness(stack, bb);
            let p = psnr(stack, oracle).unwrap();
            eprintln!("{label:<26} {g:>9.4} {b:>9.5} {p:>10.2}");
        }
        let tag = format!("{name}-{:.0}", fraction * 100.0);
        let (mx, my) = ((bb.0 + bb.2) / 2, (bb.1 + bb.3) / 2);
        let sb = (
            mx.saturating_sub(180).max(bb.0),
            my.saturating_sub(150).max(bb.1),
            (mx + 180).min(bb.2),
            (my + 150).min(bb.3),
        );
        let row: Vec<Image> = [0usize, 3, labels().len(), labels().len() + 1]
            .iter()
            .map(|&i| crop(&stacks[i], sb))
            .collect();
        save_png(&sheet(&row), &format!("{tag}-stacks"), sheet_gain);
    }

    // Contact sheets: the six best frames (top row) and the six worst (bottom row) of a measure, moved onto the reference
    // and cropped, so that only the sharpness differs.
    // At most 360 x 300 pixels around the middle of the points, so that a full-frame recording stays small.
    let (mx, my) = ((bb.0 + bb.2) / 2, (bb.1 + bb.3) / 2);
    let sb = (
        mx.saturating_sub(180).max(bb.0),
        my.saturating_sub(150).max(bb.1),
        (mx + 180).min(bb.2),
        (my + 150).min(bb.3),
    );
    let mut load = |i: usize| {
        crop(
            &warper
                .warp(&rec.read_frame(i as u32).unwrap(), &alignments[i])
                .unwrap(),
            sb,
        )
    };
    let mut rows = |order: &[usize]| -> Image {
        let best = sheet(&order.iter().take(6).map(|&i| load(i)).collect::<Vec<_>>());
        let worst = sheet(
            &order
                .iter()
                .rev()
                .take(6)
                .map(|&i| load(i))
                .collect::<Vec<_>>(),
        );
        stack_rows(&best, &worst)
    };
    for (k, label) in [(0usize, "current"), (3, "smoothed"), (1, "laplacian")] {
        let order = top(&column(k), n);
        save_png(&rows(&order), &format!("{name}-{label}"), sheet_gain);
        eprintln!(
            "{label}: best {:?} worst {:?}",
            &order[..6],
            &order[n - 6..]
        );
    }
    let order = top(&truth, n);
    save_png(&rows(&order), &format!("{name}-oracle"), sheet_gain);
    eprintln!("oracle: best {:?} worst {:?}", &order[..6], &order[n - 6..]);
    eprintln!("total {:.0?}", t0.elapsed());
}

#[test]
#[ignore]
fn study_short_recordings() {
    let base = common::re_local();
    for (name, path, gain) in [
        ("jupiter", "testdata/astropix/JUPITER.AVI", 1.0),
        ("clavius", "testdata/astropix/CLAVIUS.AVI", 1.0),
        ("sunspots", "testdata/astropix/SUNSPOTS.AVI", 1.0),
    ] {
        let path = base.join(path);
        if !path.exists() {
            eprintln!("{name}: not found, skipped");
            continue;
        }
        let mut rec = Recording::open(&path).unwrap();
        study(name, &mut rec, &[0.3, 0.5], gain);
    }
}

#[test]
#[ignore]
fn study_long_recording() {
    let Some(path) = std::env::var_os("PLANETS_STUDY_LONG").map(PathBuf::from) else {
        eprintln!("PLANETS_STUDY_LONG not set, skipped");
        return;
    };
    let mut rec = Recording::open(&path).unwrap();
    study("long", &mut rec, &[0.1, 0.3], 3.0);
}

// ---------------------------------------------------------------------------------------------------------------------
// Controlled experiment: one Jupiter frame, degraded by a known blur and constant noise

#[test]
#[ignore]
fn study_degraded_jupiter() {
    let base_path = common::re_local().join("testdata/astropix/JUPITER.AVI");
    let Ok(mut rec) = Recording::open(&base_path) else {
        eprintln!("JUPITER.AVI not found, skipped");
        return;
    };
    let base = rec.read_frame(0).unwrap();
    let candidates = find_alignpoints(&base, &PointParams::default());
    let points = apply_threshold(&candidates, default_threshold(candidates.len()));
    let align_params = AlignParams::default();
    let reference = Reference::new(&base, points, &align_params);
    let n = 150usize;
    for noise in [0.0f32, 0.01, 0.02, 0.04] {
        let mut rng = Lcg(42);
        let mut blurs = Vec::new();
        let mut values: Vec<Vec<f64>> = Vec::new();
        for _ in 0..n {
            let blur = (rng.next() * 2.0) as f32;
            let shift = (
                (rng.next() * 5.0) as isize - 2,
                (rng.next() * 5.0) as isize - 2,
            );
            let frame = degrade(&base, blur, noise, shift, &mut rng);
            let a = reference.align_frame(&frame);
            values.push(measures(
                &Planes::new(&frame),
                &reference,
                &a,
                align_params.box_size as usize,
            ));
            blurs.push(f64::from(-blur));
        }
        eprintln!(
            "\nnoise sigma {noise}: Spearman of the measure against the true sharpness (-blur sigma), {n} frames"
        );
        for (k, label) in labels().iter().enumerate() {
            let col: Vec<f64> = values.iter().map(|v| v[k]).collect();
            eprintln!("  {label:<26} {:>7.3}", spearman(&col, &blurs));
            if k == 4 || k == 11 {
                let avg = |lo: f64, hi: f64| {
                    let sel: Vec<f64> = col
                        .iter()
                        .zip(&blurs)
                        .filter(|(_, b)| **b <= -lo && **b > -hi)
                        .map(|(v, _)| *v)
                        .collect();
                    sel.iter().sum::<f64>() / sel.len().max(1) as f64
                };
                eprintln!(
                    "      mean value for blur 0-0.5: {:.5}, 0.5-1: {:.5}, 1-1.5: {:.5}, 1.5-2: {:.5}",
                    avg(0.0, 0.5),
                    avg(0.5, 1.0),
                    avg(1.0, 1.5),
                    avg(1.5, 2.1)
                );
            }
        }
    }
}
