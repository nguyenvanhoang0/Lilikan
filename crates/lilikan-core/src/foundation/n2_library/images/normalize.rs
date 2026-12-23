//! Chuẩn hóa trước khi giữ hàng ghi. Trần nguồn theo tham_so_mac_dinh.toml [thu_vien].
use crate::common::error::{AppError, FieldError};
use image::{
    AnimationDecoder, DynamicImage, ImageDecoder, ImageFormat, ImageReader, codecs::gif::GifDecoder,
};
use std::io::{Cursor, Read};
// Quyết định TL P-A50 ngày 23/12.
pub(super) const DEFAULT_LIMIT: u32 = 24;
pub(super) const MAX_BYTES: u64 = 20 * 1024 * 1024;
pub(super) const MAX_EDGE: u32 = 12000;
pub(super) struct Data {
    pub bytes: Vec<u8>,
    pub mime: &'static str,
    pub width: u32,
    pub height: u32,
}
pub(super) fn invalid() -> AppError {
    let mut e = AppError::new("input.invalid");
    e.fields = Some(vec![FieldError {
        field: "file".into(),
        reason_key: "unsupported_image".into(),
    }]);
    e
}
fn large() -> AppError {
    AppError::new("input.too_large")
}
fn edge(w: u32, h: u32) -> Result<(), AppError> {
    if w.max(h) > MAX_EDGE {
        return Err(large());
    }
    if w.min(h) == 0 {
        return Err(invalid());
    }
    Ok(())
}
pub(super) fn read(
    input: impl Read,
    size: u64,
    before_decode: impl FnOnce(),
) -> Result<Data, AppError> {
    if size > MAX_BYTES {
        return Err(large());
    }
    let mut src = Vec::new();
    input.take(MAX_BYTES + 1).read_to_end(&mut src)?;
    if src.len() as u64 > MAX_BYTES {
        return Err(large());
    }
    let format = image::guess_format(&src).map_err(|_| invalid())?;
    if !matches!(
        format,
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP | ImageFormat::Gif
    ) {
        return Err(invalid());
    }
    // IHDR có thể vượt cả giới hạn nội bộ của bộ đọc PNG.
    if format == ImageFormat::Png && src.get(12..16) == Some(b"IHDR") {
        let header = src.get(16..24).ok_or_else(invalid)?;
        let (fields, _) = header.as_chunks::<4>();
        edge(u32::from_be_bytes(fields[0]), u32::from_be_bytes(fields[1]))?;
    }
    match format {
        ImageFormat::Jpeg => check_jpeg(&src)?,
        ImageFormat::WebP => check_webp(&src)?,
        ImageFormat::Png if !src.ends_with(b"IEND\xaeB`\x82") => return Err(invalid()),
        _ => {}
    }
    let mime = format.to_mime_type();
    let mut decoder = ImageReader::with_format(Cursor::new(&src), format)
        .into_decoder()
        .map_err(|_| invalid())?;
    let (width, height) = decoder.dimensions();
    edge(width, height)?;
    if format == ImageFormat::Gif {
        drop(decoder);
        let bytes = gif_blocks(&src)?;
        let frames = GifDecoder::new(Cursor::new(&bytes))
            .map_err(|_| invalid())?
            .into_frames();
        before_decode();
        let mut any = false;
        for frame in frames {
            frame.map_err(|_| invalid())?;
            any = true
        }
        if !any {
            return Err(invalid());
        }
        return Ok(Data {
            bytes,
            width,
            height,
            mime,
        });
    }
    let orientation = decoder.orientation().map_err(|_| invalid())?;
    before_decode();
    let mut pixels = DynamicImage::from_decoder(decoder).map_err(|_| invalid())?;
    pixels.apply_orientation(orientation);
    let mut out = Cursor::new(Vec::new());
    pixels.write_to(&mut out, format).map_err(|_| invalid())?;
    Ok(Data {
        bytes: out.into_inner(),
        width: pixels.width(),
        height: pixels.height(),
        mime,
    })
}

// Giữ nguyên bảng màu, LZW, điều khiển khung và vòng lặp. Không sao chép
// comment, XMP hay phần mở rộng ứng dụng khác sang kho.
fn gif_blocks(src: &[u8]) -> Result<Vec<u8>, AppError> {
    let mut rest = src;
    fn take<'a>(s: &mut &'a [u8], n: usize) -> Result<&'a [u8], AppError> {
        let (part, tail) = s.split_at_checked(n).ok_or_else(invalid)?;
        *s = tail;
        Ok(part)
    }
    fn palette(s: &mut &[u8], flags: u8) -> Result<(), AppError> {
        if flags & 128 != 0 {
            take(s, 6usize << (flags & 7))?;
        }
        Ok(())
    }
    let header = take(&mut rest, 13)?;
    palette(&mut rest, header[10])?;
    let mut out = src[..src.len() - rest.len()].to_vec();
    loop {
        let start = rest;
        let keep = match take(&mut rest, 1)?[0] {
            0x3b => {
                out.push(0x3b);
                return Ok(out);
            }
            0x2c => {
                let desc = take(&mut rest, 9)?;
                edge(
                    u16::from_le_bytes([desc[4], desc[5]]).into(),
                    u16::from_le_bytes([desc[6], desc[7]]).into(),
                )?;
                palette(&mut rest, desc[8])?;
                take(&mut rest, 1)?;
                true
            }
            0x21 => match take(&mut rest, 1)?[0] {
                0xf9 => {
                    if rest.first() != Some(&4) || rest.get(5) != Some(&0) {
                        return Err(invalid());
                    }
                    true
                }
                0xff => {
                    (rest.starts_with(b"\x0bNETSCAPE2.0") || rest.starts_with(b"\x0bANIMEXTS1.0"))
                        && rest.get(12..14) == Some(&[3, 1])
                        && rest.get(16) == Some(&0)
                }
                _ => false,
            },
            _ => return Err(invalid()),
        };
        loop {
            let n = take(&mut rest, 1)?[0];
            if n == 0 {
                break;
            }
            take(&mut rest, n.into())?;
        }
        if keep {
            out.extend_from_slice(&start[..start.len() - rest.len()]);
        }
    }
}

// Chỉ FF D9 ở luồng chính mới kết thúc ảnh. Bỏ qua toàn bộ đoạn có
// độ dài (kể cả ảnh con EXIF), giữ đúng ranh giới giữa các lượt quét.
fn check_jpeg(src: &[u8]) -> Result<(), AppError> {
    let mut rest = src.strip_prefix(&[0xff, 0xd8]).ok_or_else(invalid)?;
    let mut scan = false;
    loop {
        if scan {
            let offset = rest.iter().position(|&b| b == 0xff).ok_or_else(invalid)?;
            rest = &rest[offset..];
        }
        rest = rest.strip_prefix(&[0xff]).ok_or_else(invalid)?;
        while rest.first() == Some(&0xff) {
            rest = &rest[1..];
        }
        let (&marker, tail) = rest.split_first().ok_or_else(invalid)?;
        rest = tail;
        match marker {
            0xd9 => return Ok(()),
            0x00 | 0xd0..=0xd7 if scan => continue,
            0x01 => continue,
            0x00 | 0xd0..=0xd8 => return Err(invalid()),
            _ => {}
        }
        let [hi, lo, ..] = *rest else {
            return Err(invalid());
        };
        let len = usize::from(u16::from_be_bytes([hi, lo]));
        if len < 2 {
            return Err(invalid());
        }
        rest = rest.get(len..).ok_or_else(invalid)?;
        scan = marker == 0xda;
    }
}

// RIFF tính cả WEBP và byte đệm. Độ dài mỗi khối không gồm byte đệm.
fn check_webp(src: &[u8]) -> Result<(), AppError> {
    fn size(header: &[u8]) -> Result<usize, AppError> {
        let bytes = header.get(4..8).ok_or_else(invalid)?;
        Ok(u32::from_le_bytes(bytes.try_into().map_err(|_| invalid())?) as usize)
    }
    let body = src.get(8..).ok_or_else(invalid)?;
    if size(src)? != body.len() {
        return Err(invalid());
    }
    let mut rest = body.strip_prefix(b"WEBP").ok_or_else(invalid)?;
    while !rest.is_empty() {
        let n = size(rest)?;
        rest = rest
            .get(8..)
            .and_then(|data| data.get(n..))
            .and_then(|data| data.get(n % 2..))
            .ok_or_else(invalid)?;
    }
    Ok(())
}
