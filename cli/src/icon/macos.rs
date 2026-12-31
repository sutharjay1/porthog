//! Finds the icon an installed app shows in the Finder.

use std::ffi::{CStr, c_char, c_void};
use std::fs;
use std::ptr::null;

type Ref = *const c_void;

const UTF8: u32 = 0x0800_0100;

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFBundleCreate(allocator: Ref, url: Ref) -> Ref;
    fn CFBundleGetValueForInfoDictionaryKey(bundle: Ref, key: Ref) -> Ref;
    fn CFGetTypeID(value: Ref) -> usize;
    fn CFRelease(value: Ref);
    fn CFStringCreateWithCString(allocator: Ref, text: *const c_char, encoding: u32) -> Ref;
    fn CFStringGetCString(text: Ref, buffer: *mut c_char, size: isize, encoding: u32) -> u8;
    fn CFStringGetTypeID() -> usize;
    fn CFURLCreateFromFileSystemRepresentation(
        allocator: Ref,
        path: *const u8,
        length: isize,
        is_folder: u8,
    ) -> Ref;
}

/// The icon file of the app that `program` belongs to. Most helpers sit
/// inside the app they help, so the outermost app counts.
pub fn file(program: &str) -> Option<String> {
    let (start, _) = program.split_once(".app/")?;
    let app = format!("{start}.app");
    let name = icon_name(&app)?;
    // The name comes from the app. It must stay in the app's own folder.
    if name.contains('/') {
        return None;
    }
    let name = name.strip_suffix(".icns").unwrap_or(&name);
    let path = format!("{app}/Contents/Resources/{name}.icns");
    fs::metadata(&path).is_ok().then_some(path)
}

fn icon_name(app: &str) -> Option<String> {
    // SAFETY: every reference is checked before use, and those from a
    // Create call are released once. The value from a Get call belongs to
    // the bundle, which lives until the text has been copied out.
    unsafe {
        let url =
            CFURLCreateFromFileSystemRepresentation(null(), app.as_ptr(), app.len() as isize, 1);
        if url.is_null() {
            return None;
        }
        let bundle = CFBundleCreate(null(), url);
        CFRelease(url);
        if bundle.is_null() {
            return None;
        }
        let key = CFStringCreateWithCString(null(), c"CFBundleIconFile".as_ptr(), UTF8);
        let value = CFBundleGetValueForInfoDictionaryKey(bundle, key);
        let mut buffer = [0 as c_char; 512];
        let read = !value.is_null()
            && CFGetTypeID(value) == CFStringGetTypeID()
            && CFStringGetCString(value, buffer.as_mut_ptr(), buffer.len() as isize, UTF8) != 0;
        CFRelease(key);
        CFRelease(bundle);
        read.then(|| {
            CStr::from_ptr(buffer.as_ptr())
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| !name.is_empty())
    }
}

/// A PNG from an `.icns` file, large enough to stay sharp in a block.
pub fn png(path: &str) -> Option<Vec<u8>> {
    pick(&fs::read(path).ok()?).map(<[u8]>::to_vec)
}

/// The file is a list of pictures: four letters for the kind, four bytes for
/// the length including these eight, then the picture.
fn pick(file: &[u8]) -> Option<&[u8]> {
    // 256, 512, 128 and 64 pixels wide.
    const KINDS: [&[u8; 4]; 6] = [b"ic08", b"ic13", b"ic09", b"ic14", b"ic07", b"ic12"];
    let mut best: Option<(usize, &[u8])> = None;
    let mut rest = file.strip_prefix(b"icns")?.get(4..)?;
    while let Some((head, _)) = rest.split_first_chunk::<8>() {
        let length = u32::from_be_bytes([head[4], head[5], head[6], head[7]]) as usize;
        let Some(picture) = rest.get(8..length) else {
            break;
        };
        // Old apps can hold JPEG 2000 here, which only Safari shows.
        if picture.starts_with(b"\x89PNG")
            && let Some(rank) = KINDS.iter().position(|kind| **kind == head[..4])
            && best.is_none_or(|(found, _)| rank < found)
        {
            best = Some((rank, picture));
        }
        rest = &rest[length..];
    }
    best.map(|(_, picture)| picture)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn icns(pictures: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
        let mut file = b"icns\0\0\0\0".to_vec();
        for (kind, picture) in pictures {
            file.extend(*kind);
            file.extend((picture.len() as u32 + 8).to_be_bytes());
            file.extend(*picture);
        }
        file
    }

    #[test]
    fn picks_the_smallest_sharp_png() {
        let file = icns(&[
            (b"ic09", b"\x89PNG large"),
            (b"ic07", b"\x89PNG small"),
            (b"ic13", b"\x89PNG sharp"),
            (b"ic08", b"jpeg 2000"),
            (b"info", b"\x89PNG other"),
        ]);
        assert_eq!(pick(&file), Some(&b"\x89PNG sharp"[..]));
    }

    #[test]
    fn survives_a_broken_file() {
        assert_eq!(pick(b""), None);
        assert_eq!(pick(b"icns"), None);
        assert_eq!(pick(b"icns\0\0\0\0ic07\0\0\0\0"), None);
        assert_eq!(pick(b"icns\0\0\0\0ic07\xff\xff\xff\xffabc"), None);
    }

    #[test]
    fn reads_the_icon_of_an_app() {
        // Every Mac has the Finder.
        let finder = "/System/Library/CoreServices/Finder.app/Contents/MacOS/Finder";
        let path = file(finder).unwrap();
        assert!(png(&path).unwrap().starts_with(b"\x89PNG"), "{path}");
        assert_eq!(file("/usr/libexec/rapportd"), None);
        assert_eq!(file("/no/Such.app/Contents/MacOS/such"), None);
    }
}
