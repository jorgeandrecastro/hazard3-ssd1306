
// Copyright (C) 2026 Jorge Andre Castro
// GPL-2.0-or-later

#![no_std]
#![forbid(unsafe_code)]

// ============================================================
// DOCUMENTATION
// ============================================================

//! # hazard3-ssd1306
//!
//! Asynchronous `no_std` driver for the SSD1306 128x64 OLED display over I2C.
//!
//! Select one of two mutually exclusive backends:
//!
//! - `riscv` (default): Hazard3 async time and synchronization dependencies
//!   for RISC-V.
//! - `arm`: Embassy time and synchronization dependencies for ARM/Cortex-M.
//!
//! For Embassy, disable default features and select `arm`:
//!
//! ```toml
//! hazard3-ssd1306 = { version = "0.8", default-features = false, features = ["arm"] }
//! ```
//!
//! Do not enable features from both backend families, including their individual
//! `time-*` and `sync-*` features. A time feature is required. The application
//! must provide the selected framework's time driver.
//!
//! The crate is organized into independent layers:
//!
//! | Module          | Role                                             |
//! |-----------------|--------------------------------------------------|
//! | [`command`]     | SSD1306 opcodes and I2C control bytes            |
//! | [`font`]        | 5x7 font, glyph indices, ASCII-to-glyph mapping  |
//! | [`framebuffer`] | 1024-byte RAM buffer + `draw_pixel`              |
//! | `graphics`      | Primitives: lines, rectangles, bitmaps           |
//! | `text`          | `draw_char`, `draw_str`, `draw_text`, `draw_i16` |
//! | [`driver`]      | `Ssd1306<I>`: I2C init + flush                   |
//!
//! All drawing methods are implemented on [`FrameBuffer`]; [`Ssd1306`]
//! accesses it through `Deref`, so the `oled.draw_rect(...)` API remains unchanged.
//!
//! # Example
//!
//! ```rust,no_run
//! use hazard3_ssd1306::Ssd1306;
//! use embedded_hal_async::i2c::I2c;
//!
//! async fn display<I: I2c>(i2c: I) -> Result<(), I::Error> {
//!     let mut oled = Ssd1306::new(i2c, 0x3C);
//!     oled.init().await?;
//!
//!     oled.draw_rect(0, 0, 128, 64, true);
//!     oled.draw_i16(0, 0, -1234);
//!     oled.flush().await
//! }
//! ```

// ============================================================
// BACKEND SELECTION
// ============================================================

#[cfg(all(
    any(feature = "time-riscv", feature = "sync-riscv"),
    any(feature = "time-arm", feature = "sync-arm")
))]
compile_error!("Hazard3 RISC-V and Embassy ARM features are mutually exclusive; disable default features when selecting ARM.");

#[cfg(not(any(feature = "time-riscv", feature = "time-arm")))]
compile_error!("Select a time backend: enable \"riscv\" or \"arm\" (or the corresponding \"time-*\" feature).");

// ============================================================
// DISPLAY CONSTANTS
// ============================================================

/// Display width in pixels.
pub const SCREEN_WIDTH: usize = 128;

/// Display height in pixels.
pub const SCREEN_HEIGHT: usize = 64;

/// Number of pages (1 page = 8 pixels high).
pub const PAGES: usize = SCREEN_HEIGHT / 8;

// ============================================================
// MODULES
// ============================================================

pub mod command;
#[cfg(any(feature = "time-riscv", feature = "time-arm"))]
pub mod driver;
pub mod font;
pub mod framebuffer;

mod graphics;
mod text;

// ============================================================
// PUBLIC API
// ============================================================

#[cfg(any(feature = "time-riscv", feature = "time-arm"))]
pub use driver::Ssd1306;
pub use framebuffer::FrameBuffer;
