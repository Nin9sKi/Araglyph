// Generates assets/araglyph.ico at native Windows resolutions (16..256 px)
// using 8x8 supersampled rendering of the Araglyph emblem:
// cyan (#00D8F0) Latin 'A' fused with a flowing Arabic calligraphic arch
// crossbar and diamond nuqta on a deep slate rounded squircle.

fn sd_rounded_box(px: f64, py: f64, cx: f64, cy: f64, hx: f64, hy: f64, r: f64) -> f64 {
    let dx = (px - cx).abs() - (hx - r);
    let dy = (py - cy).abs() - (hy - r);
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r
}

fn point_in_poly(x: f64, y: f64, poly: &[(f64, f64)]) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if ((yi > y) != (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi) + xi) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn in_arch_crossbar(x: f64, y: f64) -> bool {
    if !(31.5..=68.5).contains(&x) {
        return false;
    }
    let u = ((x - 50.0) / 18.5).clamp(-1.0, 1.0);
    let y_top = 54.0 + 5.5 * u * u;
    let y_bot = 61.5 + 5.0 * u * u;
    let half_w = 5.5 + (y - 18.0) * (24.5 / 62.0);
    (x - 50.0).abs() <= half_w && y >= y_top && y <= y_bot
}

fn sample_color(x: f64, y: f64) -> [f64; 4] {
    let d_box = sd_rounded_box(x, y, 50.0, 50.0, 46.0, 46.0, 22.0);
    if d_box > 0.0 {
        return [0.0, 0.0, 0.0, 0.0];
    }

    let t = ((x + y) / 200.0).clamp(0.0, 1.0);
    let mut r = 18.0 * (1.0 - t) + 8.0 * t;
    let mut g = 29.0 * (1.0 - t) + 14.0 * t;
    let mut b = 39.0 * (1.0 - t) + 20.0 * t;

    if d_box > -2.1 {
        let a = 0.30;
        r = r * (1.0 - a) + 0.0 * a;
        g = g * (1.0 - a) + 216.0 * a;
        b = b * (1.0 - a) + 240.0 * a;
    }

    let a_poly = [
        (44.5, 18.0),
        (55.5, 18.0),
        (80.0, 80.0),
        (67.5, 80.0),
        (50.0, 33.0),
        (32.5, 80.0),
        (20.0, 80.0),
    ];
    let in_a = point_in_poly(x, y, &a_poly);
    let in_arch = in_arch_crossbar(x, y);
    let in_nuqta = (x - 50.0).abs() + (y - 74.5).abs() <= 7.0;

    if in_nuqta {
        return [74.0, 235.0, 255.0, 1.0];
    }
    if in_a || in_arch {
        let gt = (((x - 15.0) * 0.45 + (y - 12.0) * 0.55) / 76.0).clamp(0.0, 1.0);
        let (cr, cg, cb) = if gt < 0.5 {
            let k = gt / 0.5;
            (
                74.0 * (1.0 - k),
                235.0 * (1.0 - k) + 216.0 * k,
                255.0 * (1.0 - k) + 240.0 * k,
            )
        } else {
            let k = (gt - 0.5) / 0.5;
            (
                0.0,
                216.0 * (1.0 - k) + 170.0 * k,
                240.0 * (1.0 - k) + 198.0 * k,
            )
        };
        return [cr, cg, cb, 1.0];
    }

    [r, g, b, 1.0]
}

fn main() {
    let sizes = [16usize, 20, 24, 32, 48, 64, 128, 256];
    let mut ico = vec![0u8, 0, 1, 0, sizes.len() as u8, 0];
    let mut data = Vec::new();
    for n in sizes {
        let stride = n.div_ceil(32) * 4;
        let len = 40 + 4 * n * n + stride * n;
        let dim = if n == 256 { 0u8 } else { n as u8 };
        ico.extend([dim, dim, 0, 0, 1, 0, 32, 0]);
        ico.extend((len as u32).to_le_bytes());
        ico.extend(((6 + sizes.len() * 16 + data.len()) as u32).to_le_bytes());
        for v in [
            40u32,
            n as u32,
            2 * n as u32,
            0x200001,
            0,
            (4 * n * n) as u32,
            0,
            0,
            0,
            0,
        ] {
            data.extend(v.to_le_bytes());
        }
        let mut mask = vec![0u8; stride * n];
        for row in 0..n {
            for x in 0..n {
                let mut pr = 0.0;
                let mut pg = 0.0;
                let mut pb = 0.0;
                let mut pa = 0.0;
                for sy in 0..8 {
                    let fy =
                        100.0 * ((n - 1 - row) as f64 + (sy as f64 + 0.5) / 8.0) / n as f64;
                    for sx in 0..8 {
                        let fx = 100.0 * (x as f64 + (sx as f64 + 0.5) / 8.0) / n as f64;
                        let [cr, cg, cb, ca] = sample_color(fx, fy);
                        pr += cr * ca;
                        pg += cg * ca;
                        pb += cb * ca;
                        pa += ca;
                    }
                }
                if pa <= 0.001 {
                    mask[row * stride + x / 8] |= 128 >> (x % 8);
                    data.extend([0, 0, 0, 0]);
                } else {
                    let r = (pr / pa).round().clamp(0.0, 255.0) as u8;
                    let g = (pg / pa).round().clamp(0.0, 255.0) as u8;
                    let b = (pb / pa).round().clamp(0.0, 255.0) as u8;
                    let a = ((pa / 64.0) * 255.0).round().clamp(0.0, 255.0) as u8;
                    data.extend([b, g, r, a]);
                }
            }
        }
        data.extend(mask);
    }
    ico.extend(data);
    std::fs::write("assets/araglyph.ico", &ico).unwrap();
}
