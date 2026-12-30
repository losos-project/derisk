//! Running the detector, and the buffer it writes its results to.

use std::sync::{Mutex, PoisonError};

use crate::{Bgr, bindings as ffi};

/// The library keeps its weights in globals it fills on the first call and
/// is not safe to enter twice at once: every call goes through this lock.
static LIBRARY: Mutex<()> = Mutex::new(());

/// One face as the library writes it: how sure it is (0 to 100), x, y,
/// width, height, then five landmarks as x and y. The last is unused.
pub type Record = [i16; ffi::FACEDETECTION_RESULT_STRIDE_SHORTS as usize];

/// The result buffer: an `int` count, then a [`Record`] for each face.
/// Words, so that it is aligned for the `int` the C++ writes through a cast.
struct Results(Box<[u32]>);

impl Results {
    /// The words the library may write.
    const WORDS: usize = ffi::FACEDETECTION_RESULT_BUFFER_SIZE as usize / 4;
    /// The words of one [`Record`].
    const RECORD: usize = ffi::FACEDETECTION_RESULT_STRIDE_SHORTS as usize / 2;

    fn new() -> Self {
        Self(vec![0; Self::WORDS].into_boxed_slice())
    }

    /// The faces the last search wrote.
    fn records(&self) -> impl Iterator<Item = Record> {
        let count = usize::try_from(self.0[0].cast_signed()).unwrap_or(0);
        let (records, _) = self.0[1..].as_chunks::<{ Self::RECORD }>();
        records.iter().take(count).map(Self::record)
    }

    /// The shorts of one face, in the machine's byte order.
    fn record(words: &[u32; Self::RECORD]) -> Record {
        std::array::from_fn(|n| {
            let [a, b, c, d] = words[n / 2].to_ne_bytes();
            i16::from_ne_bytes(if n.is_multiple_of(2) { [a, b] } else { [c, d] })
        })
    }
}

// A newer library with more results than its buffer holds would write past
// it, so it does not build.
const _: () = {
    let faces = ffi::FACEDETECTION_RESULT_MAX_FACES as usize * Results::RECORD;
    assert!(faces < Results::WORDS, "the count needs a word too");
};

/// The memory a search needs, kept for the next one.
pub struct Search {
    results: Results,
    /// The library takes the picture through a mutable pointer, so it reads
    /// a copy of the caller's rather than a cast of a shared borrow.
    image: Vec<u8>,
}

impl Default for Search {
    fn default() -> Self {
        Self::new()
    }
}

impl Search {
    /// Memory for searches. The library's weights are filled on the first.
    #[must_use]
    pub fn new() -> Self {
        Self {
            results: Results::new(),
            image: Vec::new(),
        }
    }

    /// The faces in `image`, in the library's order, the surest first.
    ///
    /// Waits while another thread is searching. The library ends the
    /// process when there is no memory for its layers.
    pub fn run(&mut self, image: &Bgr<'_>) -> impl Iterator<Item = Record> + use<'_> {
        self.image.clear();
        self.image.extend_from_slice(image.data);
        {
            let _library = LIBRARY.lock().unwrap_or_else(PoisonError::into_inner);
            // SAFETY: the result buffer is FACEDETECTION_RESULT_BUFFER_SIZE
            // bytes and aligned for what is written into it. The image is
            // our own copy, and Bgr::new checked that it holds every row and
            // that the library's `int` sizes do not overflow. The lock keeps
            // any other call out of the library's globals.
            unsafe {
                ffi::facedetect_cnn(
                    self.results.0.as_mut_ptr().cast(),
                    self.image.as_mut_ptr(),
                    image.width,
                    image.height,
                    image.stride,
                )
            };
        }
        self.results.records()
    }
}

#[cfg(test)]
mod tests;
