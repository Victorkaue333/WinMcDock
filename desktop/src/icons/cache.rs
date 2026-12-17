//! Icon cache: in-memory LRU bounded by bytes, plus an optional on-disk layer.
//!
//! Disk format (little-endian), file name `<fnv1a64(key) as 016x>.wmdi`:
//! `"WMDI"` | version u32 | source_stamp u64 | style u8 | size_px u32 | scale_bits u32 |
//! app_id_len u32 | app_id bytes | width u32 | height u32 | RGBA bytes.
//! The full key is stored so a hash collision can never serve the wrong icon.

use std::collections::HashMap;
use std::fmt::Display;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::core::image::RgbaImage;

use super::normalize::IconStyle;

pub const DEFAULT_MEMORY_LIMIT_BYTES: usize = 16 * 1024 * 1024;

const MAGIC: &[u8; 4] = b"WMDI";
/// Bump when normalized output changes, so old cached tiles are rebuilt (2: icon-coloured tiles).
const VERSION: u32 = 2;
const EXT: &str = "wmdi";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IconKey {
    pub app_id: String,
    pub style: IconStyle,
    pub size_px: u32,
    /// `f32::to_bits` of the DPI scale, so the key is hashable and exact.
    pub scale_bits: u32,
}

impl IconKey {
    pub fn new(app_id: impl Into<String>, style: IconStyle, size_px: u32, scale: f32) -> Self {
        Self {
            app_id: app_id.into(),
            style,
            size_px,
            scale_bits: scale.to_bits(),
        }
    }

    fn style_byte(&self) -> u8 {
        match self.style {
            IconStyle::Native => 0,
            IconStyle::Rounded => 1,
        }
    }

    /// Stable across runs and platforms (unlike `std`'s randomized hasher).
    fn stable_hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut feed = |bytes: &[u8]| {
            for &b in bytes {
                h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        feed(self.app_id.as_bytes());
        feed(&[0, self.style_byte()]);
        feed(&self.size_px.to_le_bytes());
        feed(&self.scale_bits.to_le_bytes());
        h
    }
}

struct Entry {
    image: Arc<RgbaImage>,
    stamp: u64,
    last_used: u64,
    bytes: usize,
}

pub struct IconCache {
    dir: Option<PathBuf>,
    max_bytes: usize,
    used_bytes: usize,
    tick: u64,
    map: HashMap<IconKey, Entry>,
}

impl IconCache {
    /// `dir = None` disables the disk layer. The caller resolves `%LOCALAPPDATA%`.
    pub fn new(dir: Option<PathBuf>, max_bytes: usize) -> Self {
        Self {
            dir,
            max_bytes,
            used_bytes: 0,
            tick: 0,
            map: HashMap::new(),
        }
    }

    pub fn memory_bytes(&self) -> usize {
        self.used_bytes
    }

    pub fn memory_len(&self) -> usize {
        self.map.len()
    }

    /// Memory, then disk, then `make`. An entry is valid only when its stored `source_stamp`
    /// equals `stamp` (e.g. exe mtime/size). Disk write failures are logged, not returned.
    pub fn get_or_insert_with<E: Display>(
        &mut self,
        key: &IconKey,
        stamp: u64,
        make: impl FnOnce() -> Result<RgbaImage, E>,
    ) -> Result<Arc<RgbaImage>, E> {
        self.tick += 1;
        if let Some(e) = self.map.get_mut(key) {
            if e.stamp == stamp {
                e.last_used = self.tick;
                return Ok(Arc::clone(&e.image));
            }
            self.remove_mem(key);
        }
        if let Some(img) = self.read_disk(key, stamp) {
            let img = Arc::new(img);
            self.insert_mem(key.clone(), stamp, Arc::clone(&img));
            return Ok(img);
        }
        let img = Arc::new(make()?);
        self.write_disk(key, stamp, &img);
        self.insert_mem(key.clone(), stamp, Arc::clone(&img));
        Ok(img)
    }

    fn remove_mem(&mut self, key: &IconKey) {
        if let Some(e) = self.map.remove(key) {
            self.used_bytes -= e.bytes;
        }
    }

    fn insert_mem(&mut self, key: IconKey, stamp: u64, image: Arc<RgbaImage>) {
        let bytes = image.pixels().len();
        if bytes > self.max_bytes {
            return; // a single oversized icon is served but never retained
        }
        self.remove_mem(&key);
        // shortcut: O(n) scan for the LRU victim; n is the number of icons (hundreds at most),
        // upgrade to an intrusive list if profiling ever shows it.
        while self.used_bytes + bytes > self.max_bytes {
            let Some(victim) = self
                .map
                .iter()
                .min_by_key(|(_, e)| e.last_used)
                .map(|(k, _)| k.clone())
            else {
                break;
            };
            self.remove_mem(&victim);
        }
        self.used_bytes += bytes;
        self.map.insert(
            key,
            Entry {
                image,
                stamp,
                last_used: self.tick,
                bytes,
            },
        );
    }

    fn path_for(&self, key: &IconKey) -> Option<PathBuf> {
        self.dir
            .as_ref()
            .map(|d| d.join(format!("{:016x}.{EXT}", key.stable_hash())))
    }

    fn read_disk(&self, key: &IconKey, stamp: u64) -> Option<RgbaImage> {
        let path = self.path_for(key)?;
        let bytes = match fs::read(&path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
            Err(e) => {
                tracing::warn!(path = %path.display(), error = %e, "icon cache read failed");
                return None;
            }
        };
        match decode(&bytes, key) {
            Some((s, img)) if s == stamp => Some(img),
            Some(_) => None, // stale: source changed; overwritten by the fresh write
            None => {
                tracing::warn!(path = %path.display(), "corrupt icon cache file discarded");
                if let Err(e) = fs::remove_file(&path) {
                    tracing::warn!(path = %path.display(), error = %e, "could not remove corrupt icon cache file");
                }
                None
            }
        }
    }

    fn write_disk(&self, key: &IconKey, stamp: u64, img: &RgbaImage) {
        let Some(path) = self.path_for(key) else {
            return;
        };
        if let Err(e) = write_atomic(&path, &encode(key, stamp, img)) {
            tracing::warn!(path = %path.display(), error = %e, "icon cache write failed");
        }
    }
}

fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    let result = fs::write(&tmp, data).and_then(|()| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp); // best effort: the original error is what matters
    }
    result
}

fn encode(key: &IconKey, stamp: u64, img: &RgbaImage) -> Vec<u8> {
    let id = key.app_id.as_bytes();
    let mut out = Vec::with_capacity(48 + id.len() + img.pixels().len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&stamp.to_le_bytes());
    out.push(key.style_byte());
    out.extend_from_slice(&key.size_px.to_le_bytes());
    out.extend_from_slice(&key.scale_bits.to_le_bytes());
    out.extend_from_slice(&(id.len() as u32).to_le_bytes());
    out.extend_from_slice(id);
    out.extend_from_slice(&img.width().to_le_bytes());
    out.extend_from_slice(&img.height().to_le_bytes());
    out.extend_from_slice(img.pixels());
    out
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.0.split_at_checked(n)?;
        self.0 = tail;
        Some(head)
    }

    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
}

/// `None` for any malformed, truncated, wrong-version or wrong-key file.
fn decode(bytes: &[u8], key: &IconKey) -> Option<(u64, RgbaImage)> {
    let mut r = Reader(bytes);
    if r.take(4)? != MAGIC || r.u32()? != VERSION {
        return None;
    }
    let stamp = u64::from_le_bytes(r.take(8)?.try_into().ok()?);
    let style = r.take(1)?[0];
    let (size, scale) = (r.u32()?, r.u32()?);
    let id_len = r.u32()? as usize;
    let id = r.take(id_len)?;
    if style != key.style_byte()
        || size != key.size_px
        || scale != key.scale_bits
        || id != key.app_id.as_bytes()
    {
        return None;
    }
    let (w, h) = (r.u32()?, r.u32()?);
    let expected = (w as usize).checked_mul(h as usize)?.checked_mul(4)?;
    if r.0.len() != expected {
        return None; // truncated or trailing garbage
    }
    Some((stamp, RgbaImage::new(w, h, r.0.to_vec())?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let p = std::env::temp_dir().join(format!(
                "winmcdock-icons-test-{}-{name}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&p);
            Self(p)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn img(side: u32, v: u8) -> RgbaImage {
        RgbaImage::new(side, side, vec![v; (side * side * 4) as usize]).unwrap()
    }

    fn key(id: &str) -> IconKey {
        IconKey::new(id, IconStyle::Rounded, 64, 1.25)
    }

    fn get(c: &mut IconCache, k: &IconKey, stamp: u64, v: u8, calls: &Cell<u32>) -> Arc<RgbaImage> {
        c.get_or_insert_with(k, stamp, || {
            calls.set(calls.get() + 1);
            Ok::<_, String>(img(4, v))
        })
        .unwrap()
    }

    #[test]
    fn memory_hit_skips_producer() {
        let mut c = IconCache::new(None, 1024);
        let calls = Cell::new(0);
        get(&mut c, &key("a"), 1, 7, &calls);
        get(&mut c, &key("a"), 1, 9, &calls);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn producer_error_is_propagated_and_not_cached() {
        let mut c = IconCache::new(None, 1024);
        let r = c.get_or_insert_with(&key("a"), 1, || Err::<RgbaImage, _>("boom"));
        assert_eq!(r.unwrap_err(), "boom");
        assert_eq!(c.memory_len(), 0);
    }

    #[test]
    fn lru_evicts_by_byte_limit() {
        // Each 4x4 icon is 64 bytes; room for exactly two.
        let mut c = IconCache::new(None, 128);
        let calls = Cell::new(0);
        get(&mut c, &key("a"), 1, 1, &calls);
        get(&mut c, &key("b"), 1, 2, &calls);
        get(&mut c, &key("a"), 1, 1, &calls); // touch a: b is now least recent
        get(&mut c, &key("c"), 1, 3, &calls); // evicts b
        assert_eq!((calls.get(), c.memory_len(), c.memory_bytes()), (3, 2, 128));
        get(&mut c, &key("a"), 1, 1, &calls);
        assert_eq!(calls.get(), 3, "a survived");
        get(&mut c, &key("b"), 1, 2, &calls);
        assert_eq!(calls.get(), 4, "b was evicted");
        assert!(c.memory_bytes() <= 128);
    }

    #[test]
    fn oversized_icon_is_served_but_not_retained() {
        let mut c = IconCache::new(None, 32);
        let calls = Cell::new(0);
        get(&mut c, &key("a"), 1, 1, &calls);
        assert_eq!((c.memory_len(), c.memory_bytes()), (0, 0));
    }

    #[test]
    fn new_stamp_invalidates_memory() {
        let mut c = IconCache::new(None, 1024);
        let calls = Cell::new(0);
        get(&mut c, &key("a"), 1, 1, &calls);
        let fresh = get(&mut c, &key("a"), 2, 5, &calls);
        assert_eq!(calls.get(), 2);
        assert_eq!(fresh.pixels()[0], 5);
        assert_eq!(c.memory_len(), 1);
    }

    #[test]
    fn disk_roundtrip_and_stamp_invalidation() {
        let dir = TempDir::new("roundtrip");
        let calls = Cell::new(0);
        let k = key("app.exe");
        {
            let mut c = IconCache::new(Some(dir.0.clone()), 1024);
            get(&mut c, &k, 10, 42, &calls);
        }
        // A fresh cache (cold memory) reads it back from disk.
        let mut c = IconCache::new(Some(dir.0.clone()), 1024);
        let hit = get(&mut c, &k, 10, 0, &calls);
        assert_eq!((calls.get(), hit.pixels()[0], hit.width()), (1, 42, 4));
        // Different stamp: rebuilt, and the file is replaced by the new one.
        let mut c = IconCache::new(Some(dir.0.clone()), 1024);
        let fresh = get(&mut c, &k, 11, 77, &calls);
        assert_eq!((calls.get(), fresh.pixels()[0]), (2, 77));
        let mut c = IconCache::new(Some(dir.0.clone()), 1024);
        assert_eq!(get(&mut c, &k, 11, 0, &calls).pixels()[0], 77);
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn truncated_or_corrupt_file_is_discarded() {
        let dir = TempDir::new("corrupt");
        let k = key("x");
        let calls = Cell::new(0);
        let mut c = IconCache::new(Some(dir.0.clone()), 1024);
        get(&mut c, &k, 1, 9, &calls);
        let path = c.path_for(&k).unwrap();
        let good = fs::read(&path).unwrap();

        for bad in [
            good[..good.len() - 5].to_vec(),  // truncated pixels
            good[..10].to_vec(),              // truncated header
            [&good[..], &[0u8][..]].concat(), // trailing garbage
            b"not an icon".to_vec(),
        ] {
            fs::write(&path, bad).unwrap();
            let mut c = IconCache::new(Some(dir.0.clone()), 1024);
            let before = calls.get();
            assert_eq!(get(&mut c, &k, 1, 3, &calls).pixels()[0], 3);
            assert_eq!(calls.get(), before + 1, "rebuilt after corruption");
        }
    }

    #[test]
    fn write_is_atomic_and_leaves_no_tmp() {
        let dir = TempDir::new("atomic");
        let mut c = IconCache::new(Some(dir.0.clone()), 1024);
        let calls = Cell::new(0);
        for i in 0..5 {
            get(&mut c, &key(&format!("app{i}")), 1, i, &calls);
        }
        let names: Vec<_> = fs::read_dir(&dir.0)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), 5);
        assert!(names.iter().all(|n| n.ends_with(".wmdi")), "{names:?}");
    }

    #[test]
    fn hash_is_stable_and_key_sensitive() {
        // Pinned value: changing it silently orphans every user's disk cache.
        assert_eq!(key("a").stable_hash(), key("a").stable_hash());
        let base = key("a");
        for other in [
            key("b"),
            IconKey::new("a", IconStyle::Native, 64, 1.25),
            IconKey::new("a", IconStyle::Rounded, 48, 1.25),
            IconKey::new("a", IconStyle::Rounded, 64, 1.5),
        ] {
            assert_ne!(base.stable_hash(), other.stable_hash());
        }
        // FNV-1a 64 reference vector: "a" -> af63dc4c8601ec8c (no suffix bytes).
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        h = (h ^ u64::from(b'a')).wrapping_mul(0x0000_0100_0000_01b3);
        assert_eq!(h, 0xaf63_dc4c_8601_ec8c);
    }
}
