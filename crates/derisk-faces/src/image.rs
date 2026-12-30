//! Making the picture the detector reads from a webcam's frame.

use derisk_nearest::Nearest;

/// Converts a YUYV (YUV 4:2:2) frame, as most webcams send, to packed BGR
/// in `out`, with BT.601's limited-range coefficients.
pub fn yuyv_to_bgr(yuyv: &[u8], width: u32, height: u32, out: &mut Vec<u8>) {
    let pixels = width as usize * height as usize;
    out.clear();
    out.reserve(pixels * 3);
    for quad in yuyv.as_chunks::<4>().0.iter().take(pixels / 2) {
        let (u, v) = (i32::from(quad[1]) - 128, i32::from(quad[3]) - 128);
        for y in [quad[0], quad[2]] {
            let c = 298 * (i32::from(y) - 16);
            out.extend::<[u8; 3]>([
                ((c + 516 * u + 128) >> 8).nearest(),
                ((c - 100 * u - 208 * v + 128) >> 8).nearest(),
                ((c + 409 * v + 128) >> 8).nearest(),
            ]);
        }
    }
}

/// Converts an 8-bit greyscale frame (an infrared camera's) to BGR in `out`.
pub fn grey_to_bgr(grey: &[u8], width: u32, height: u32, out: &mut Vec<u8>) {
    out.clear();
    out.extend(
        grey.iter()
            .take(width as usize * height as usize)
            .flat_map(|&g| [g, g, g]),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webcam_frames_become_bgr() {
        let mut out = Vec::new();
        // Black, then white, in YUYV.
        yuyv_to_bgr(&[16, 128, 235, 128], 2, 1, &mut out);
        assert_eq!(out, [0, 0, 0, 255, 255, 255]);
        grey_to_bgr(&[7, 9], 2, 1, &mut out);
        assert_eq!(out, [7, 7, 7, 9, 9, 9]);
    }
}
