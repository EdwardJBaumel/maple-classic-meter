use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FrameError {
    #[error("invalid buffer size: expected {expected} bytes, got {actual}")]
    InvalidBufferSize { expected: usize, actual: usize },
    #[error("crop rectangle ({x}, {y}, {w}x{h}) out of bounds for {img_w}x{img_h}")]
    CropOutOfBounds {
        x: u32,
        y: u32,
        w: u32,
        h: u32,
        img_w: u32,
        img_h: u32,
    },
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("png decode error: {0}")]
    PngDecode(#[from] png::DecodingError),
    #[error("png encode error: {0}")]
    PngEncode(#[from] png::EncodingError),
}

/// Rectangular region of interest inside a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    pub const fn new(x: u32, y: u32, w: u32, h: u32) -> Self {
        Self { x, y, w, h }
    }
}

/// Raw RGBA8 captured frame from a game window or replay fixture.
#[derive(Debug, Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub timestamp_ms: u64,
}

impl Frame {
    pub fn new(
        width: u32,
        height: u32,
        rgba: Vec<u8>,
        timestamp_ms: u64,
    ) -> Result<Self, FrameError> {
        let expected = (width as usize) * (height as usize) * 4;
        if rgba.len() != expected {
            return Err(FrameError::InvalidBufferSize {
                expected,
                actual: rgba.len(),
            });
        }
        Ok(Self {
            width,
            height,
            rgba,
            timestamp_ms,
        })
    }

    pub fn filled(width: u32, height: u32, rgba_pixel: [u8; 4], timestamp_ms: u64) -> Self {
        let mut rgba = Vec::with_capacity((width as usize) * (height as usize) * 4);
        for _ in 0..(width as usize * height as usize) {
            rgba.extend_from_slice(&rgba_pixel);
        }
        Self {
            width,
            height,
            rgba,
            timestamp_ms,
        }
    }

    /// Extract a grayscale ROI using BT.601 integer luma weights.
    pub fn crop_luma(&self, rect: Rect) -> Result<LumaImage, FrameError> {
        if rect.x.saturating_add(rect.w) > self.width || rect.y.saturating_add(rect.h) > self.height
        {
            return Err(FrameError::CropOutOfBounds {
                x: rect.x,
                y: rect.y,
                w: rect.w,
                h: rect.h,
                img_w: self.width,
                img_h: self.height,
            });
        }
        let mut pixels = Vec::with_capacity((rect.w as usize) * (rect.h as usize));
        let stride = (self.width as usize) * 4;
        for row in rect.y..(rect.y + rect.h) {
            let row_offset = (row as usize) * stride;
            for col in rect.x..(rect.x + rect.w) {
                let idx = row_offset + (col as usize) * 4;
                let r = self.rgba[idx] as u32;
                let g = self.rgba[idx + 1] as u32;
                let b = self.rgba[idx + 2] as u32;
                let luma = ((77 * r + 150 * g + 29 * b) >> 8) as u8;
                pixels.push(luma);
            }
        }
        Ok(LumaImage {
            width: rect.w,
            height: rect.h,
            pixels,
        })
    }

    pub fn to_luma(&self) -> LumaImage {
        self.crop_luma(Rect::new(0, 0, self.width, self.height))
            .expect("full frame crop is always valid")
    }

    pub fn load_png(path: impl AsRef<Path>, timestamp_ms: u64) -> Result<Self, FrameError> {
        let file = File::open(path)?;
        let mut decoder = png::Decoder::new(file);
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info()?;
        let mut buf = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf)?;
        let raw = &buf[..info.buffer_size()];

        let rgba = match info.color_type {
            png::ColorType::Rgba => raw.to_vec(),
            png::ColorType::Rgb => {
                let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
                for px in raw.as_chunks::<3>().0 {
                    out.extend_from_slice(&[px[0], px[1], px[2], 255]);
                }
                out
            }
            png::ColorType::Grayscale => {
                let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
                for &g in raw {
                    out.extend_from_slice(&[g, g, g, 255]);
                }
                out
            }
            png::ColorType::GrayscaleAlpha => {
                let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
                for px in raw.as_chunks::<2>().0 {
                    out.extend_from_slice(&[px[0], px[0], px[0], px[1]]);
                }
                out
            }
            png::ColorType::Indexed => {
                return Err(FrameError::InvalidBufferSize {
                    expected: (info.width * info.height * 4) as usize,
                    actual: raw.len(),
                });
            }
        };
        Self::new(info.width, info.height, rgba, timestamp_ms)
    }

    pub fn save_png(&self, path: impl AsRef<Path>) -> Result<(), FrameError> {
        let file = File::create(path)?;
        let w = BufWriter::new(file);
        let mut encoder = png::Encoder::new(w, self.width, self.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&self.rgba)?;
        Ok(())
    }
}

/// Compact 8-bit grayscale image optimized for sub-millisecond ROI operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LumaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl LumaImage {
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Result<Self, FrameError> {
        let expected = (width as usize) * (height as usize);
        if pixels.len() != expected {
            return Err(FrameError::InvalidBufferSize {
                expected,
                actual: pixels.len(),
            });
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub fn filled(width: u32, height: u32, val: u8) -> Self {
        Self {
            width,
            height,
            pixels: vec![val; (width as usize) * (height as usize)],
        }
    }

    #[inline]
    pub fn get(&self, x: u32, y: u32) -> u8 {
        self.pixels[(y as usize) * (self.width as usize) + (x as usize)]
    }

    #[inline]
    pub fn set(&mut self, x: u32, y: u32, v: u8) {
        self.pixels[(y as usize) * (self.width as usize) + (x as usize)] = v;
    }

    pub fn crop(&self, rect: Rect) -> Result<Self, FrameError> {
        if rect.x.saturating_add(rect.w) > self.width || rect.y.saturating_add(rect.h) > self.height
        {
            return Err(FrameError::CropOutOfBounds {
                x: rect.x,
                y: rect.y,
                w: rect.w,
                h: rect.h,
                img_w: self.width,
                img_h: self.height,
            });
        }
        let mut pixels = Vec::with_capacity((rect.w as usize) * (rect.h as usize));
        for y in rect.y..(rect.y + rect.h) {
            let start = (y as usize) * (self.width as usize) + (rect.x as usize);
            pixels.extend_from_slice(&self.pixels[start..start + (rect.w as usize)]);
        }
        Ok(Self {
            width: rect.w,
            height: rect.h,
            pixels,
        })
    }

    /// Bilinear resize to target dimensions (used to normalize glyphs and simulate filtered UI scaling).
    pub fn resize_bilinear(&self, dst_w: u32, dst_h: u32) -> Self {
        if dst_w == 0 || dst_h == 0 || self.width == 0 || self.height == 0 {
            return Self::filled(dst_w, dst_h, 0);
        }
        let mut out = vec![0u8; (dst_w as usize) * (dst_h as usize)];
        let x_ratio = if dst_w > 1 {
            (self.width - 1) as f32 / (dst_w - 1) as f32
        } else {
            0.0
        };
        let y_ratio = if dst_h > 1 {
            (self.height - 1) as f32 / (dst_h - 1) as f32
        } else {
            0.0
        };

        for dy in 0..dst_h {
            let sy = dy as f32 * y_ratio;
            let y0 = sy.floor() as u32;
            let y1 = (y0 + 1).min(self.height - 1);
            let fy = sy - y0 as f32;
            for dx in 0..dst_w {
                let sx = dx as f32 * x_ratio;
                let x0 = sx.floor() as u32;
                let x1 = (x0 + 1).min(self.width - 1);
                let fx = sx - x0 as f32;

                let p00 = self.get(x0, y0) as f32;
                let p10 = self.get(x1, y0) as f32;
                let p01 = self.get(x0, y1) as f32;
                let p11 = self.get(x1, y1) as f32;

                let top = p00 + fx * (p10 - p00);
                let bot = p01 + fx * (p11 - p01);
                let val = (top + fy * (bot - top)).round().clamp(0.0, 255.0) as u8;
                out[(dy as usize) * (dst_w as usize) + (dx as usize)] = val;
            }
        }
        Self {
            width: dst_w,
            height: dst_h,
            pixels: out,
        }
    }

    /// Nearest-neighbor integer upscaling (simulates sharp 2x UI scaling).
    pub fn scale_nearest(&self, factor: u32) -> Self {
        let factor = factor.max(1);
        let dst_w = self.width * factor;
        let dst_h = self.height * factor;
        let mut out = vec![0u8; (dst_w as usize) * (dst_h as usize)];
        for y in 0..self.height {
            for x in 0..self.width {
                let v = self.get(x, y);
                for ky in 0..factor {
                    for kx in 0..factor {
                        let dx = x * factor + kx;
                        let dy = y * factor + ky;
                        out[(dy as usize) * (dst_w as usize) + (dx as usize)] = v;
                    }
                }
            }
        }
        Self {
            width: dst_w,
            height: dst_h,
            pixels: out,
        }
    }

    /// Lightweight 3x3 Gaussian-like smoothing kernel (simulates MapleStory "Default Ratio (Filter Applied)").
    pub fn apply_bilinear_filter_blur(&self) -> Self {
        let mut out = self.pixels.clone();
        if self.width < 3 || self.height < 3 {
            return self.clone();
        }
        for y in 1..(self.height - 1) {
            for x in 1..(self.width - 1) {
                let sum: u32 = self.get(x - 1, y - 1) as u32
                    + 2 * self.get(x, y - 1) as u32
                    + self.get(x + 1, y - 1) as u32
                    + 2 * self.get(x - 1, y) as u32
                    + 4 * self.get(x, y) as u32
                    + 2 * self.get(x + 1, y) as u32
                    + self.get(x - 1, y + 1) as u32
                    + 2 * self.get(x, y + 1) as u32
                    + self.get(x + 1, y + 1) as u32;
                out[(y as usize) * (self.width as usize) + (x as usize)] = ((sum + 8) >> 4) as u8;
            }
        }
        Self {
            width: self.width,
            height: self.height,
            pixels: out,
        }
    }

    /// Compute a 64-bit difference perceptual hash (dHash) over a 9x8 downsampled grid.
    /// Used to gate expensive OCR (minimap title) and match static 32x32 ETC item icons.
    pub fn dhash_64(&self) -> u64 {
        let small = self.resize_bilinear(9, 8);
        let mut hash: u64 = 0;
        let mut bit = 0u32;
        for y in 0..8 {
            for x in 0..8 {
                if small.get(x, y) > small.get(x + 1, y) {
                    hash |= 1u64 << bit;
                }
                bit += 1;
            }
        }
        hash
    }

    /// Convert to RGBA8 Frame (useful for saving debug inspector crops).
    pub fn to_rgba_frame(&self, timestamp_ms: u64) -> Frame {
        let mut rgba = Vec::with_capacity(self.pixels.len() * 4);
        for &g in &self.pixels {
            rgba.extend_from_slice(&[g, g, g, 255]);
        }
        Frame {
            width: self.width,
            height: self.height,
            rgba,
            timestamp_ms,
        }
    }

    /// Saves a grayscale image directly to a PNG file on disk (used for calibration snapshots).
    pub fn save_png(&self, path: impl AsRef<Path>) -> Result<(), FrameError> {
        let file = File::create(path)?;
        let w = BufWriter::new(file);
        let mut encoder = png::Encoder::new(w, self.width.max(1), self.height.max(1));
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&self.pixels)?;
        Ok(())
    }

    /// Encodes a compact grayscale PNG data URL (`data:image/png;base64,...`) for live
    /// Frame Inspector visual debugging (auto-downscales wide crops to <= 380px).
    pub fn encode_png_data_url(&self) -> Option<String> {
        if self.width == 0 || self.height == 0 {
            return None;
        }
        let preview = if self.width > 380 {
            let scale = 380.0 / self.width as f32;
            let new_h = ((self.height as f32) * scale).round().max(1.0) as u32;
            self.resize_bilinear(380, new_h)
        } else {
            self.clone()
        };
        let mut buf = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut buf, preview.width, preview.height);
            encoder.set_color(png::ColorType::Grayscale);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().ok()?;
            writer.write_image_data(&preview.pixels).ok()?;
        }
        Some(format!("data:image/png;base64,{}", encode_base64(&buf)))
    }
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[inline]
pub fn hamming_distance(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dhash_is_stable_under_mild_blur_and_distinct_for_different_patterns() {
        let mut a = LumaImage::filled(32, 32, 20);
        for y in 4..28 {
            for x in 4..16 {
                a.set(x, y, 240);
            }
        }
        let a_blurred = a.apply_bilinear_filter_blur();
        let mut b = LumaImage::filled(32, 32, 20);
        for y in 4..28 {
            for x in 16..28 {
                b.set(x, y, 240);
            }
        }
        assert!(hamming_distance(a.dhash_64(), a_blurred.dhash_64()) <= 4);
        assert!(hamming_distance(a.dhash_64(), b.dhash_64()) >= 16);
    }

    #[test]
    fn crop_luma_checks_bounds() {
        let frame = Frame::filled(16, 16, [255, 255, 255, 255], 0);
        assert!(frame.crop_luma(Rect::new(0, 0, 16, 16)).is_ok());
        assert!(frame.crop_luma(Rect::new(10, 0, 8, 8)).is_err());
    }
}
