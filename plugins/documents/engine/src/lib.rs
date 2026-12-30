use std::ffi::{c_char, c_int, c_uchar, c_void};
use std::ptr::NonNull;

const LONGEST: usize = 16 * 1024;
const LARGEST_SIDE: usize = 20_000;

unsafe extern "C" {
    fn reading_start(model: *const c_char, size: c_int) -> *mut c_void;
    fn reading_page(
        reader: *mut c_void,
        grey: *const c_uchar,
        width: c_int,
        height: c_int,
        dots: c_int,
    );
    fn reading_line(
        reader: *mut c_void,
        left: c_int,
        top: c_int,
        width: c_int,
        height: c_int,
        out: *mut c_char,
        most: c_int,
    ) -> c_int;
    fn reading_sureness(reader: *mut c_void) -> c_int;
    fn reading_clear(reader: *mut c_void);
    fn reading_end(reader: *mut c_void);
    #[cfg(target_arch = "wasm32")]
    fn __wasm_call_ctors();
}

#[cfg(target_arch = "wasm32")]
fn prepare() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| unsafe { __wasm_call_ctors() });
}

#[cfg(not(target_arch = "wasm32"))]
fn prepare() {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub left: usize,
    pub top: usize,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub text: String,
    pub sureness: u8,
}

pub struct Reader {
    engine: NonNull<c_void>,
    page: Option<(usize, usize)>,
}

fn model() -> Option<Vec<u8>> {
    let packed = include_bytes!(concat!(env!("OUT_DIR"), "/model"));
    miniz_oxide::inflate::decompress_to_vec(packed).ok()
}

fn whole(value: usize) -> Option<c_int> {
    c_int::try_from(value).ok()
}

impl Reader {
    #[must_use]
    pub fn start() -> Option<Self> {
        prepare();
        let model = model()?;
        let size = whole(model.len())?;
        let engine = unsafe { reading_start(model.as_ptr().cast(), size) };
        NonNull::new(engine).map(|engine| Self { engine, page: None })
    }

    #[must_use]
    pub fn open(&mut self, grey: &[u8], width: usize, height: usize, dots: usize) -> bool {
        self.close();
        let is_whole = width.checked_mul(height) == Some(grey.len());
        let is_sized = (1..=LARGEST_SIDE).contains(&width) && (1..=LARGEST_SIDE).contains(&height);
        let (Some(wide), Some(high), Some(dots)) = (whole(width), whole(height), whole(dots))
        else {
            return false;
        };
        if !is_whole || !is_sized {
            return false;
        }
        unsafe { reading_page(self.engine.as_ptr(), grey.as_ptr(), wide, high, dots) };
        self.page = Some((width, height));
        true
    }

    #[must_use]
    pub fn line(&mut self, area: Area) -> Option<Line> {
        let (width, height) = self.page?;
        let is_inside = area.left.checked_add(area.width)? <= width
            && area.top.checked_add(area.height)? <= height
            && area.width > 0
            && area.height > 0;
        if !is_inside {
            return None;
        }
        let (left, top) = (whole(area.left)?, whole(area.top)?);
        let (wide, high) = (whole(area.width)?, whole(area.height)?);
        let mut out = vec![0_u8; LONGEST];
        let engine = self.engine.as_ptr();
        let size = unsafe {
            reading_line(
                engine,
                left,
                top,
                wide,
                high,
                out.as_mut_ptr().cast(),
                whole(LONGEST)?,
            )
        };
        out.truncate(usize::try_from(size).ok()?);
        let text = String::from_utf8(out).ok()?.trim().to_owned();
        let sureness = unsafe { reading_sureness(engine) };
        Some(Line {
            text,
            sureness: u8::try_from(sureness.clamp(0, 100)).unwrap_or_default(),
        })
    }

    pub fn close(&mut self) {
        if self.page.take().is_some() {
            unsafe { reading_clear(self.engine.as_ptr()) };
        }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        unsafe { reading_end(self.engine.as_ptr()) };
    }
}
