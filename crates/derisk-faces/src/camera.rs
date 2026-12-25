//! Counting the faces the camera sees, frame by frame.

/// Searches a second: enough to notice someone within a moment of their
/// looking, few enough that the search stays a small share of one core.
const FPS: u32 = 4;
const WIDTH: u32 = 320;
const HEIGHT: u32 = 240;

#[cfg(target_os = "linux")]
pub fn watch(args: &[String]) -> Result<(), String> {
    use std::{
        io::Write,
        time::{Duration, Instant},
    };

    use derisk_faces::{Bgr, Detector, grey_to_bgr, yuyv_to_bgr};
    use v4l::{
        FourCC,
        buffer::Type,
        io::{mmap::Stream, traits::CaptureStream},
        video::Capture,
    };

    use crate::{CONFIDENCE, option};

    let confidence = option(args, "--confidence")?.unwrap_or(CONFIDENCE);
    let fps: u32 = option(args, "--fps")?.unwrap_or(FPS).clamp(1, 30);
    let device: Option<String> = option(args, "--device")?;
    let Some(device) = open_camera(device.as_deref()) else {
        println!("camera none");
        return Ok(());
    };

    let mut format = device.format().map_err(|e| e.to_string())?;
    format.width = WIDTH;
    format.height = HEIGHT;
    format.fourcc = FourCC::new(b"YUYV");
    let format = device.set_format(&format).map_err(|e| e.to_string())?;
    let grey = match &format.fourcc.repr {
        b"YUYV" => false,
        b"GREY" => true,
        other => {
            return Err(format!(
                "the camera sends {}, not YUYV or GREY",
                String::from_utf8_lossy(other)
            ));
        }
    };
    let (width, height) = (format.width, format.height);
    // Ask the camera itself for few frames, where it lets us: fewer to
    // copy, and a slower sensor uses less power. The pacing below holds
    // either way.
    if let Ok(mut params) = device.params() {
        params.interval = v4l::Fraction::new(1, fps);
        let _ = device.set_params(&params);
    }
    let mut stream =
        Stream::with_buffers(&device, Type::VideoCapture, 2).map_err(|e| e.to_string())?;

    // The camera on one thread and the search on another, with room for
    // one frame between them: a frame that arrives while the last is still
    // being searched replaces nothing and is dropped, so the count is
    // always of a recent frame and memory holds two at most.
    let (frames, searched) = crossbeam_channel::bounded::<Vec<u8>>(1);
    let period = Duration::from_secs(1) / fps;
    std::thread::scope(|scope| {
        let searcher = scope.spawn(move || -> Result<(), String> {
            let mut detector = Detector::new();
            let mut bgr = Vec::new();
            let mut out = std::io::stdout().lock();
            for frame in searched {
                if grey {
                    grey_to_bgr(&frame, width, height, &mut bgr);
                } else {
                    yuyv_to_bgr(&frame, width, height, &mut bgr);
                }
                let image =
                    Bgr::new(&bgr, width, height, width as usize * 3).map_err(|e| e.to_string())?;
                let faces = detector.detect(&image, confidence).count();
                // The session stopped reading: nothing more to do.
                if writeln!(out, "faces {faces}")
                    .and_then(|()| out.flush())
                    .is_err()
                {
                    return Ok(());
                }
            }
            Ok(())
        });
        let mut next = Instant::now();
        let captured = loop {
            let (frame, _) = match stream.next() {
                Ok(frame) => frame,
                Err(e) => break Err(e.to_string()),
            };
            if Instant::now() < next {
                continue;
            }
            next = Instant::now() + period;
            match frames.try_send(frame.to_vec()) {
                Ok(()) | Err(crossbeam_channel::TrySendError::Full(_)) => {}
                // The searcher ended: the session went away, or it failed.
                Err(crossbeam_channel::TrySendError::Disconnected(_)) => break Ok(()),
            }
        };
        drop(frames);
        let searched = searcher
            .join()
            .unwrap_or_else(|_| Err("the search panicked".into()));
        captured.and(searched)
    })
}

#[cfg(not(target_os = "linux"))]
pub fn watch(_args: &[String]) -> Result<(), String> {
    println!("camera none");
    Ok(())
}

/// The camera at `path`, or the first device that captures video.
#[cfg(target_os = "linux")]
fn open_camera(path: Option<&str>) -> Option<v4l::Device> {
    use v4l::capability::Flags;
    let captures = |device: &v4l::Device| {
        device
            .query_caps()
            .is_ok_and(|caps| caps.capabilities.contains(Flags::VIDEO_CAPTURE))
    };
    if let Some(path) = path {
        return v4l::Device::with_path(path).ok().filter(captures);
    }
    // A camera registers several nodes (metadata, a second stream); the
    // first that captures video is the picture.
    (0..64).find_map(|index| v4l::Device::new(index).ok().filter(captures))
}
