#![allow(dead_code)]

use std::fs;
use std::path::PathBuf;

pub fn output_path(file_name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("output")
        .join("samples");
    fs::create_dir_all(&dir).expect("sample output directory should be creatable");
    dir.join(file_name)
}

/// Builds a small RGB PNG showing white "SAMPLE IMAGE" text on a red
/// background, used by the picture and shape samples.
///
/// The PNG is encoded by hand (uncompressed "stored" DEFLATE blocks plus the
/// required Adler-32/CRC-32 checksums) so the samples stay self-contained and
/// pull in no image or font dependencies.
pub fn sample_png_bytes() -> Vec<u8> {
    const SCALE: usize = 4;
    const GLYPH_W: usize = 5;
    const GLYPH_H: usize = 7;
    const SPACING: usize = 1;
    const PAD: usize = 10;
    const BACKGROUND: [u8; 3] = [0xC0, 0x30, 0x30];
    const TEXT: [u8; 3] = [0xFF, 0xFF, 0xFF];

    let chars: Vec<char> = "SAMPLE IMAGE".chars().collect();
    let width = chars.len() * (GLYPH_W + SPACING) * SCALE + PAD * 2;
    let height = GLYPH_H * SCALE + PAD * 2;

    // Raw image data: one scanline per row, each prefixed with a filter byte.
    let mut raw = Vec::with_capacity(height * (1 + width * 3));
    for y in 0..height {
        raw.push(0); // filter type 0 (None)
        for x in 0..width {
            let color = if glyph_pixel_set(&chars, x, y, SCALE, GLYPH_W, GLYPH_H, SPACING, PAD) {
                TEXT
            } else {
                BACKGROUND
            };
            raw.extend_from_slice(&color);
        }
    }

    let mut png = Vec::new();
    png.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&u32::try_from(width).unwrap().to_be_bytes());
    ihdr.extend_from_slice(&u32::try_from(height).unwrap().to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]); // 8-bit depth, colour type 2 (RGB)
    write_png_chunk(&mut png, b"IHDR", &ihdr);
    write_png_chunk(&mut png, b"IDAT", &zlib_stored(&raw));
    write_png_chunk(&mut png, b"IEND", &[]);
    png
}

/// Returns true when the pixel at `(x, y)` falls on a lit glyph pixel of the
/// rendered text.
#[allow(clippy::too_many_arguments)]
fn glyph_pixel_set(
    chars: &[char],
    x: usize,
    y: usize,
    scale: usize,
    glyph_w: usize,
    glyph_h: usize,
    spacing: usize,
    pad: usize,
) -> bool {
    if x < pad || y < pad {
        return false;
    }
    let glyph_row = (y - pad) / scale;
    if glyph_row >= glyph_h {
        return false;
    }
    let column = (x - pad) / scale;
    let cell = glyph_w + spacing;
    let glyph_column = column % cell;
    if glyph_column >= glyph_w {
        return false; // inter-character spacing
    }
    let Some(&ch) = chars.get(column / cell) else {
        return false;
    };
    let row_bits = glyph_bitmap(ch)[glyph_row];
    (row_bits >> (glyph_w - 1 - glyph_column)) & 1 == 1
}

/// A minimal 5x7 uppercase bitmap font covering the characters in the sample
/// text. Each byte is one row; the low `GLYPH_W` bits are pixels, MSB first.
fn glyph_bitmap(ch: char) -> [u8; 7] {
    match ch {
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'I' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111,
        ],
        'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111,
        ],
        _ => [0; 7], // space and anything unmapped render blank
    }
}

/// Wraps `data` in a zlib stream using uncompressed DEFLATE "stored" blocks.
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01]; // zlib header (deflate, default window)
    let mut offset = 0;
    loop {
        let len = (data.len() - offset).min(0xFFFF);
        let final_block = offset + len >= data.len();
        out.push(u8::from(final_block));
        let len16 = u16::try_from(len).unwrap();
        out.extend_from_slice(&len16.to_le_bytes());
        out.extend_from_slice(&(!len16).to_le_bytes());
        out.extend_from_slice(&data[offset..offset + len]);
        offset += len;
        if final_block {
            break;
        }
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

/// Appends a length-prefixed, CRC-checked PNG chunk.
fn write_png_chunk(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&u32::try_from(data.len()).unwrap().to_be_bytes());
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let mut crc_input = Vec::with_capacity(4 + data.len());
    crc_input.extend_from_slice(chunk_type);
    crc_input.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_input).to_be_bytes());
}

fn adler32(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}
