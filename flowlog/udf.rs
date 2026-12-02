// External functions (UDFs) for flowlog/ddisasm_x64.dl.
//
// ddisasm's functors (src/Functors.cpp) read bytes from the binary through
// GTIRB.  These read the same bytes from a flat image file of the binary's
// initialized sections, named by the BDD_IMAGE environment variable and
// written by flowlog/mkimage.py (little endian):
//   u64 magic 'BDDIMG02', u64 nranges, u64 nforward (always 0 here),
//   nranges  * { u64 start, u64 size, u64 blob_offset },   sorted by start
//   nforward * { u64 start, u64 size, u64 target }         (unused)
//   blob bytes
// Semantics follow src/Functors.cpp; the helpers after them stand in for
// Soufflé intrinsics that FlowLog spells differently.

use std::sync::OnceLock;

struct Image {
    data: Vec<u8>,
    count: usize,
    blob: usize,
}

impl Image {
    fn load() -> Image {
        let empty = Image { data: Vec::new(), count: 0, blob: 0 };
        let Ok(path) = std::env::var("BDD_IMAGE") else {
            eprintln!("functors: BDD_IMAGE not set");
            return empty;
        };
        let Ok(data) = std::fs::read(&path) else {
            eprintln!("functors: cannot open {path}");
            return empty;
        };
        if data.len() < 24 || u64::from_le_bytes(data[0..8].try_into().unwrap()) != 0x3230474D49444442 {
            eprintln!("functors: bad magic in {path}");
            return empty;
        }
        let count = u64::from_le_bytes(data[8..16].try_into().unwrap()) as usize;
        let fwd_count = u64::from_le_bytes(data[16..24].try_into().unwrap()) as usize;
        let blob = 24 + count * 24 + fwd_count * 24;
        Image { data, count, blob }
    }

    #[inline]
    fn word(&self, at: usize) -> u64 {
        u64::from_le_bytes(self.data[at..at + 8].try_into().unwrap())
    }

    #[inline]
    fn range(&self, i: usize) -> (u64, u64, u64) {
        let b = 24 + i * 24;
        (self.word(b), self.word(b + 8), self.word(b + 16))
    }

    /// Offset of `size` readable bytes at `ea`, if [ea, ea+size) lies inside
    /// one initialized range (ddisasm refuses reads that run off the end of a
    /// byte interval).
    #[inline]
    fn at(&self, ea: u64, size: u64) -> Option<usize> {
        if self.count == 0 {
            return None;
        }
        // last range with start <= ea
        let (mut lo, mut hi) = (0usize, self.count);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.range(mid).0 <= ea {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        if lo == 0 {
            return None;
        }
        let (start, len, off) = self.range(lo - 1);
        let d = ea.wrapping_sub(start);
        if d >= len || d.wrapping_add(size) > len {
            return None;
        }
        Some(self.blob + (off + d) as usize)
    }

    fn bytes(&self, ea: u64, size: u64) -> Option<&[u8]> {
        self.at(ea, size).map(|p| &self.data[p..p + size as usize])
    }
}

static IMG: OnceLock<Image> = OnceLock::new();

fn img() -> &'static Image {
    IMG.get_or_init(Image::load)
}

pub fn functor_data_valid(ea: u64, size: u64) -> u64 {
    if !matches!(size, 1 | 2 | 4 | 8) {
        return 0;
    }
    img().at(ea, size).is_some() as u64
}

pub fn functor_data_unsigned(ea: u64, size: u64) -> u64 {
    let Some(b) = (if matches!(size, 1 | 2 | 4 | 8) { img().bytes(ea, size) } else { None }) else {
        return 0;
    };
    match size {
        1 => b[0] as u64,
        2 => u16::from_le_bytes(b.try_into().unwrap()) as u64,
        4 => u32::from_le_bytes(b.try_into().unwrap()) as u64,
        _ => u64::from_le_bytes(b.try_into().unwrap()),
    }
}

pub fn functor_data_signed(ea: u64, size: u64) -> i64 {
    let Some(b) = (if matches!(size, 1 | 2 | 4 | 8) { img().bytes(ea, size) } else { None }) else {
        return 0;
    };
    match size {
        1 => b[0] as i8 as i64,
        2 => i16::from_le_bytes(b.try_into().unwrap()) as i64,
        4 => i32::from_le_bytes(b.try_into().unwrap()) as i64,
        _ => i64::from_le_bytes(b.try_into().unwrap()),
    }
}

pub fn functor_aligned(ea: u64, size: u64) -> u64 {
    if size == 0 {
        return ea; // C++ would trap; never reached by the rules
    }
    ea.wrapping_add((size.wrapping_sub(ea % size)) % size)
}

pub fn functor_choose_max(val1: i64, val2: i64, id1: u64, id2: u64) -> u64 {
    if val1 <= val2 { id2 } else { id1 }
}

pub fn to_string_hex(value: u64) -> String {
    format!("{value:x}")
}

// ---- stand-ins for Soufflé intrinsics -------------------------------------

/// `as(x, number)` on an unsigned: Soufflé reinterprets the bits.
pub fn bdd_u2i(x: u64) -> i64 {
    x as i64
}

/// `as(x, unsigned)` on a number.
pub fn bdd_i2u(x: i64) -> u64 {
    x as u64
}

pub fn bdd_min_u(a: u64, b: u64) -> u64 {
    a.min(b)
}

pub fn bdd_max_u(a: u64, b: u64) -> u64 {
    a.max(b)
}

pub fn bdd_min_i(a: i64, b: i64) -> i64 {
    a.min(b)
}

pub fn bdd_max_i(a: i64, b: i64) -> i64 {
    a.max(b)
}

/// Soufflé's substr: std::string::substr on bytes; an index past the end
/// gives the empty string (Soufflé warns and returns "").
pub fn bdd_substr(s: String, i: i64, n: i64) -> String {
    let b = s.as_bytes();
    if i < 0 || i as usize > b.len() {
        return String::new();
    }
    let start = i as usize;
    let end = if n < 0 { b.len() } else { (start + n as usize).min(b.len()) };
    String::from_utf8_lossy(&b[start..end]).into_owned()
}

/// Soufflé's strlen: bytes.
pub fn bdd_strlen(s: String) -> i64 {
    s.len() as i64
}

thread_local! {
    static REGEX_CACHE: std::cell::RefCell<std::collections::HashMap<String, Option<::flowlog_runtime::regex::Regex>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// `match(p, s)` with a pattern from a relation, compiled once per pattern.
/// ddisasm_x64.dl declares it but does not call it: it uses FlowLog's own
/// `match`, which compiles such a pattern on every row.  Same semantics as
/// FlowLog's match: the whole string must match; a bad pattern matches nothing.
pub fn bdd_match(p: String, s: String) -> u64 {
    REGEX_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let re = cache
            .entry(p)
            .or_insert_with_key(|p| ::flowlog_runtime::regex::Regex::new(&format!("^(?:{p})$")).ok());
        re.as_ref().is_some_and(|re| re.is_match(&s)) as u64
    })
}
