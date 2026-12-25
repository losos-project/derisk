//! Counting the faces in a picture on disk.

use derisk_faces::{Bgr, Detector};

use crate::{CONFIDENCE, option};

pub fn count(args: &[String]) -> Result<(), String> {
    let path = args.first().ok_or("count needs a picture")?;
    let confidence = option(args, "--confidence")?.unwrap_or(CONFIDENCE);
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let (width, height, rgb) =
        ppm(&bytes).ok_or_else(|| format!("{path}: not a binary 8-bit PPM"))?;
    let bgr: Vec<u8> = rgb
        .as_chunks::<3>()
        .0
        .iter()
        .flat_map(|p| [p[2], p[1], p[0]])
        .collect();
    let image = Bgr::new(&bgr, width, height, width as usize * 3).map_err(|e| e.to_string())?;
    let mut detector = Detector::new();
    let faces: Vec<_> = detector.detect(&image, confidence).collect();
    println!("faces {}", faces.len());
    for face in faces {
        let r = face.rect;
        println!(
            "face {} at {},{} {}x{}",
            face.confidence, r.x, r.y, r.width, r.height
        );
    }
    Ok(())
}

/// A binary PPM's size and pixels: `P6`, width, height, 255, then RGB.
fn ppm(bytes: &[u8]) -> Option<(u32, u32, &[u8])> {
    let mut fields = Vec::new();
    let mut at = 0;
    while fields.len() < 4 {
        while bytes.get(at)?.is_ascii_whitespace() || *bytes.get(at)? == b'#' {
            if bytes[at] == b'#' {
                while *bytes.get(at)? != b'\n' {
                    at += 1;
                }
            }
            at += 1;
        }
        let start = at;
        while !bytes.get(at)?.is_ascii_whitespace() {
            at += 1;
        }
        fields.push(std::str::from_utf8(&bytes[start..at]).ok()?);
    }
    let (width, height): (u32, u32) = (fields[1].parse().ok()?, fields[2].parse().ok()?);
    let pixels = bytes.get(at + 1..)?;
    (fields[0] == "P6" && fields[3] == "255" && pixels.len() >= (width * height * 3) as usize)
        .then_some((width, height, pixels))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ppm_headers_are_read_with_comments() {
        let mut bytes = b"P6\n# a comment\n2 1\n255\n".to_vec();
        bytes.extend([1, 2, 3, 4, 5, 6]);
        let (w, h, pixels) = ppm(&bytes).unwrap();
        assert_eq!((w, h), (2, 1));
        assert_eq!(pixels, [1, 2, 3, 4, 5, 6]);
        assert!(ppm(b"P3\n1 1\n255\n1 2 3").is_none());
    }
}
