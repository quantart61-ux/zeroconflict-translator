//! Procedurally drawn tray glyph (chat bubble + status dot). No image files needed.

/// RGBA pixels for a `size`x`size` icon. Active = green dot, paused = gray dot.
pub fn render(size: u32, active: bool) -> Vec<u8> {
    let n = size as f32;
    let s = n / 32.0;
    let mut px = vec![0u8; (size * size * 4) as usize];
    let bubble = [229u8, 231, 235]; // #E5E7EB
    let ink = [29u8, 33, 45]; // #1D212D
    let dot = if active { [52u8, 211, 153] } else { [107u8, 114, 128] }; // #34D399 / #6B7280
    let ring = [15u8, 17, 23]; // #0F1117

    let rr = |x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32, r: f32| -> f32 {
        let cx = (x0 + x1) / 2.0;
        let cy = (y0 + y1) / 2.0;
        let hx = (x1 - x0) / 2.0 - r;
        let hy = (y1 - y0) / 2.0 - r;
        let dx = ((x - cx).abs() - hx).max(0.0);
        let dy = ((y - cy).abs() - hy).max(0.0);
        (dx * dx + dy * dy).sqrt() - r
    };
    let cov = |d: f32| (0.5 - d).clamp(0.0, 1.0);

    for yi in 0..size {
        for xi in 0..size {
            let x = xi as f32 + 0.5;
            let y = yi as f32 + 0.5;
            let mut color = [0f32; 3];
            let mut alpha = 0f32;
            let mut over = |c: [u8; 3], a: f32| {
                if a <= 0.0 {
                    return;
                }
                for i in 0..3 {
                    color[i] = color[i] * (1.0 - a) + f32::from(c[i]) * a;
                }
                alpha = alpha + a * (1.0 - alpha);
            };

            // Bubble body + tail.
            let body = rr(x, y, 2.0 * s, 4.0 * s, 26.0 * s, 21.0 * s, 5.0 * s);
            let tail = {
                // Triangle (6,20)-(12,20)-(6,27)
                let (ax, ay, bx, by, cx, cy) = (6.0 * s, 19.0 * s, 13.0 * s, 19.0 * s, 6.0 * s, 27.0 * s);
                let e = |px: f32, py: f32, qx: f32, qy: f32| (qx - px) * (y - py) - (qy - py) * (x - px);
                let inside = e(ax, ay, bx, by) >= 0.0 && e(bx, by, cx, cy) >= 0.0 && e(cx, cy, ax, ay) >= 0.0;
                if inside { -1.0 } else { 1.0 }
            };
            over(bubble, cov(body.min(tail)));
            // Two text lines.
            over(ink, cov(rr(x, y, 7.0 * s, 9.0 * s, 21.0 * s, 11.5 * s, 1.25 * s)));
            over(ink, cov(rr(x, y, 7.0 * s, 14.0 * s, 16.0 * s, 16.5 * s, 1.25 * s)));
            // Status dot with a dark ring for separation.
            let d = ((x - 25.0 * s).powi(2) + (y - 25.0 * s).powi(2)).sqrt();
            over(ring, cov(d - 6.5 * s));
            over(dot, cov(d - 4.75 * s));

            let i = ((yi * size + xi) * 4) as usize;
            if alpha > 0.0 {
                // `color` is premultiplied; store straight (non-premultiplied) RGBA.
                for c in 0..3 {
                    px[i + c] = (color[c] / alpha).round().clamp(0.0, 255.0) as u8;
                }
                px[i + 3] = (alpha * 255.0).round() as u8;
            }
        }
    }
    px
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_expected_size_and_status_color() {
        let a = render(32, true);
        let p = render(32, false);
        assert_eq!(a.len(), 32 * 32 * 4);
        let i = ((25 * 32 + 25) * 4) as usize;
        assert_eq!(&a[i..i + 3], &[52, 211, 153]);
        assert_eq!(&p[i..i + 3], &[107, 114, 128]);
        assert_eq!(a[3], 0, "corner is transparent");
    }
}
