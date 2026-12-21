//! Iconos vectoriales minúsculos (18x18 RGBA) dibujados en Rust para los botones nativos.
//! Evita fuentes de iconos y recursos externos: se generan píxeles y se pasan a CEF Image.

pub const ICON: usize = 18;
/// Tamaño del orbe de marca (Jupiter) en la barra de pestañas.
pub const ORB: usize = 26;

#[derive(Clone, Copy)]
pub enum Icon {
    Back,
    Forward,
    Reload,
    Plus,
    Close,
    Star,
    Pin,
    Moon,
    Shield,
    Gear,
}

/// Orbe de Jupiter con gradiente radial cálido y borde suave (RGBA premultiplicado).
pub fn orb_pixels() -> Vec<u8> {
    let mut buf = vec![0u8; ORB * ORB * 4];
    let c = (ORB as f32 - 1.0) / 2.0;
    let r = c - 0.6;
    for y in 0..ORB {
        for x in 0..ORB {
            let dx = x as f32 - c;
            let dy = y as f32 - c;
            let d = (dx * dx + dy * dy).sqrt();
            if d > r + 0.8 {
                continue;
            }
            let alpha = ((r + 0.8 - d).clamp(0.0, 1.0) * 255.0) as u32;
            // Luz superior-izquierda y cuerpo naranja-dorado con sombra inferior.
            let light = ((dx + dy) / (r * 2.0) + 0.5).clamp(0.0, 1.0);
            let highlight = (1.0 - ((dx + r * 0.35).powi(2) + (dy + r * 0.35).powi(2)).sqrt() / (r * 0.9)).clamp(0.0, 1.0);
            let mix = |a: f32, b: f32| -> u8 {
                let v = (a * (1.0 - highlight) + b * highlight).clamp(0.0, 255.0);
                ((v * alpha as f32 / 255.0).round()) as u8
            };
            let rr = mix(143.0 + light * 74.0, 255.0);
            let gg = mix(74.0 + light * 50.0, 232.0);
            let bb = mix(37.0 + light * 28.0, 184.0);
            let i = (y * ORB + x) * 4;
            buf[i] = rr;
            buf[i + 1] = gg;
            buf[i + 2] = bb;
            buf[i + 3] = alpha as u8;
        }
    }
    buf
}

fn set(buf: &mut [u8], x: i32, y: i32, c: [u8; 3]) {
    if x < 0 || y < 0 || x >= ICON as i32 || y >= ICON as i32 {
        return;
    }
    let i = ((y as usize) * ICON + x as usize) * 4;
    buf[i] = c[0];
    buf[i + 1] = c[1];
    buf[i + 2] = c[2];
    buf[i + 3] = 255;
}

fn line(buf: &mut [u8], x0: f32, y0: f32, x1: f32, y1: f32, thick: f32, c: [u8; 3]) {
    let half = thick / 2.0;
    let (dx, dy) = (x1 - x0, y1 - y0);
    let len2 = (dx * dx + dy * dy).max(0.0001);
    for py in 0..ICON as i32 {
        for px in 0..ICON as i32 {
            let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
            let t = (((fx - x0) * dx + (fy - y0) * dy) / len2).clamp(0.0, 1.0);
            let (cx, cy) = (x0 + t * dx, y0 + t * dy);
            let d = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            if d <= half {
                set(buf, px, py, c);
            }
        }
    }
}

fn ring_arc(buf: &mut [u8], cx: f32, cy: f32, r: f32, a0: f32, a1: f32, thick: f32, c: [u8; 3]) {
    let half = thick / 2.0;
    for py in 0..ICON as i32 {
        for px in 0..ICON as i32 {
            let (fx, fy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
            let d = (fx * fx + fy * fy).sqrt();
            if (d - r).abs() > half {
                continue;
            }
            let mut ang = fy.atan2(fx).to_degrees();
            while ang < a0 {
                ang += 360.0;
            }
            if ang <= a1 {
                set(buf, px, py, c);
            }
        }
    }
}

fn fill_poly(buf: &mut [u8], pts: &[(f32, f32)], c: [u8; 3]) {
    for py in 0..ICON as i32 {
        for px in 0..ICON as i32 {
            let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
            let mut inside = false;
            let mut j = pts.len() - 1;
            for i in 0..pts.len() {
                let (xi, yi) = pts[i];
                let (xj, yj) = pts[j];
                if ((yi > fy) != (yj > fy)) && (fx < (xj - xi) * (fy - yi) / (yj - yi) + xi) {
                    inside = !inside;
                }
                j = i;
            }
            if inside {
                set(buf, px, py, c);
            }
        }
    }
}

/// Genera los píxeles RGBA (no premultiplicados, pero con alfa 0/255) del icono.
pub fn pixels(icon: Icon, color: [u8; 3]) -> Vec<u8> {
    let mut buf = vec![0u8; ICON * ICON * 4];
    match icon {
        Icon::Back => {
            line(&mut buf, 15.0, 9.0, 4.5, 9.0, 2.0, color);
            line(&mut buf, 9.0, 4.0, 4.0, 9.0, 2.0, color);
            line(&mut buf, 9.0, 14.0, 4.0, 9.0, 2.0, color);
        }
        Icon::Forward => {
            line(&mut buf, 3.0, 9.0, 13.5, 9.0, 2.0, color);
            line(&mut buf, 9.0, 4.0, 14.0, 9.0, 2.0, color);
            line(&mut buf, 9.0, 14.0, 14.0, 9.0, 2.0, color);
        }
        Icon::Reload => {
            ring_arc(&mut buf, 9.0, 9.0, 5.5, -50.0, 240.0, 2.0, color);
            fill_poly(&mut buf, &[(12.8, 3.0), (15.2, 7.6), (10.0, 6.8)], color);
        }
        Icon::Plus => {
            line(&mut buf, 9.0, 3.5, 9.0, 14.5, 2.0, color);
            line(&mut buf, 3.5, 9.0, 14.5, 9.0, 2.0, color);
        }
        Icon::Close => {
            line(&mut buf, 4.5, 4.5, 13.5, 13.5, 1.9, color);
            line(&mut buf, 13.5, 4.5, 4.5, 13.5, 1.9, color);
        }
        Icon::Star => {
            let mut pts = Vec::new();
            for i in 0..10 {
                let r = if i % 2 == 0 { 7.2 } else { 3.1 };
                let a = (-90.0 + i as f32 * 36.0).to_radians();
                pts.push((9.0 + r * a.cos(), 9.3 + r * a.sin()));
            }
            fill_poly(&mut buf, &pts, color);
        }
        Icon::Pin => {
            // Chincheta vertical: cabeza, cuerpo y aguja.
            fill_poly(
                &mut buf,
                &[(5.0, 3.0), (13.0, 3.0), (13.0, 5.2), (5.0, 5.2)],
                color,
            );
            fill_poly(
                &mut buf,
                &[(6.0, 5.2), (12.0, 5.2), (10.4, 10.8), (7.6, 10.8)],
                color,
            );
            line(&mut buf, 9.0, 10.8, 9.0, 16.5, 1.8, color);
        }
        Icon::Moon => {
            for py in 0..ICON as i32 {
                for px in 0..ICON as i32 {
                    let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
                    let in_a = (fx - 10.0).powi(2) + (fy - 9.5).powi(2) <= 6.6f32.powi(2);
                    let in_b = (fx - 13.4).powi(2) + (fy - 6.2).powi(2) <= 5.6f32.powi(2);
                    if in_a && !in_b {
                        set(&mut buf, px, py, color);
                    }
                }
            }
        }
        Icon::Shield => {
            fill_poly(
                &mut buf,
                &[
                    (9.0, 2.0),
                    (15.2, 4.6),
                    (14.4, 11.2),
                    (9.0, 16.0),
                    (3.6, 11.2),
                    (2.8, 4.6),
                ],
                color,
            );
        }
        Icon::Gear => {
            ring_arc(&mut buf, 9.0, 9.0, 5.0, -180.0, 180.0, 2.4, color);
            for i in 0..8 {
                let a = (i as f32 * 45.0).to_radians();
                let (s, c) = (a.sin(), a.cos());
                line(
                    &mut buf,
                    9.0 + 4.6 * c,
                    9.0 + 4.6 * s,
                    9.0 + 7.2 * c,
                    9.0 + 7.2 * s,
                    2.6,
                    color,
                );
            }
        }
    }
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orb_has_gradient_center_and_transparent_corners() {
        let pix = orb_pixels();
        assert_eq!(pix.len(), ORB * ORB * 4);
        let center = ((ORB / 2) * ORB + ORB / 2) * 4;
        assert_eq!(pix[center + 3], 255);
        assert!(pix[center] > 100);
        assert_eq!(pix[3], 0);
        assert_eq!(pix[pix.len() - 1], 0);
    }
}
