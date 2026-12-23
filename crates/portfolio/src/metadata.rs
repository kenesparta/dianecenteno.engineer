//! Finds the metadata that phones and editors leave in an image.

/// Whether the file has EXIF, XMP or IPTC metadata, which can hold the
/// location, the device and the date of a photo.
///
/// Knows the formats `imagesize` is built for: JPEG, PNG and WebP. It reads
/// their structure, since the pixels can contain any sequence of bytes.
pub fn has_metadata(image: &[u8]) -> bool {
    if let Some(segments) = image.strip_prefix(b"\xff\xd8") {
        jpeg(segments)
    } else if let Some(chunks) = image.strip_prefix(b"\x89PNG\r\n\x1a\n") {
        png(chunks)
    } else if image.starts_with(b"RIFF") {
        image.get(12..).is_some_and(webp)
    } else {
        false
    }
}

/// APP1 (0xe1) is EXIF or XMP and APP13 (0xed) is IPTC. They come before the
/// pixels, which start at SOS (0xda).
fn jpeg(mut rest: &[u8]) -> bool {
    while let [0xff, marker, after @ ..] = rest {
        rest = match (marker, after) {
            (0xe1 | 0xed, _) => return true,
            (0xda, _) => return false,
            // The length counts its own two bytes.
            (_, [high, low, ..]) => {
                let length = u16::from_be_bytes([*high, *low]);
                after.get(usize::from(length)..).unwrap_or_default()
            }
            _ => return false,
        };
    }
    false
}

/// Chunks of length, type, data and checksum. XMP and older EXIF are text.
fn png(mut rest: &[u8]) -> bool {
    while let Some((length, after)) = rest.split_first_chunk() {
        let length = u32::from_be_bytes(*length) as usize;
        let text = [&b"tEXt"[..], b"zTXt", b"iTXt"].iter().any(|kind| {
            after.strip_prefix(*kind).is_some_and(|text| {
                text.starts_with(b"XML:com.adobe.xmp") || text.starts_with(b"Raw profile type ")
            })
        });
        if text || after.starts_with(b"eXIf") {
            return true;
        }
        rest = after.get(4 + length + 4..).unwrap_or_default();
    }
    false
}

/// Chunks of type, length and data, padded to an even length.
fn webp(mut rest: &[u8]) -> bool {
    while let Some((kind, after)) = rest.split_first_chunk::<4>() {
        if kind == b"EXIF" || kind == b"XMP " {
            return true;
        }
        let Some((length, data)) = after.split_first_chunk() else {
            return false;
        };
        let length = u32::from_le_bytes(*length) as usize;
        rest = data.get(length.next_multiple_of(2)..).unwrap_or_default();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jpeg_with(marker: u8, data: &[u8]) -> Vec<u8> {
        let length = u16::try_from(data.len() + 2).unwrap().to_be_bytes();
        // A JFIF header first, as cameras and editors write it.
        let mut file = b"\xff\xd8\xff\xe0\x00\x04JF\xff".to_vec();
        file.push(marker);
        file.extend(length);
        file.extend(data);
        file.extend(b"\xff\xda\x00\x02\xff\xe1 pixels");
        file
    }

    fn png_with(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
        for (kind, data) in [(b"IHDR", &[0; 13][..]), (kind, data), (b"IDAT", b"eXIf")] {
            file.extend(u32::try_from(data.len()).unwrap().to_be_bytes());
            file.extend(kind);
            file.extend(data);
            file.extend([0; 4]);
        }
        file
    }

    fn webp_with(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut file = b"RIFF\0\0\0\0WEBP".to_vec();
        // An odd length, to need the padding.
        for (kind, data) in [(b"VP8 ", &b"EXIF "[..]), (kind, data)] {
            file.extend(kind);
            file.extend(u32::try_from(data.len()).unwrap().to_le_bytes());
            file.extend(data);
            file.resize(file.len().next_multiple_of(2), 0);
        }
        file
    }

    #[test]
    fn metadata_is_found_in_every_format() {
        for image in [
            jpeg_with(0xe1, b"Exif\0\0"),
            jpeg_with(0xe1, b"http://ns.adobe.com/xap/1.0/\0"),
            jpeg_with(0xed, b"Photoshop 3.0\0"),
            png_with(b"eXIf", b"MM"),
            png_with(b"iTXt", b"XML:com.adobe.xmp\0"),
            png_with(b"zTXt", b"Raw profile type exif\0"),
            webp_with(b"EXIF", b"MM"),
            webp_with(b"XMP ", b"<x:xmpmeta/>"),
        ] {
            assert!(has_metadata(&image), "{}", image.escape_ascii());
        }
    }

    #[test]
    fn colour_profiles_and_pixels_are_not_metadata() {
        for image in [
            jpeg_with(0xe2, b"ICC_PROFILE\0"),
            png_with(b"tEXt", b"Software\0www.inkscape.org"),
            webp_with(b"ICCP", b"profile"),
        ] {
            assert!(!has_metadata(&image), "{}", image.escape_ascii());
        }
    }

    #[test]
    fn a_cut_file_does_not_panic() {
        for image in [
            jpeg_with(0xe2, b"ICC_PROFILE\0"),
            png_with(b"tEXt", b"Software\0www.inkscape.org"),
            webp_with(b"ICCP", b"profile"),
        ] {
            for end in 0..image.len() {
                assert!(!has_metadata(&image[..end]));
            }
        }
    }
}
