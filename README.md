[![crates.io](https://img.shields.io/crates/v/hazard3-ssd1306.svg)](https://crates.io/crates/hazard3-ssd1306)
[![docs.rs](https://docs.rs/hazard3-ssd1306/badge.svg)](https://docs.rs/hazard3-ssd1306)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

# hazard3-ssd1306

Asynchronous `no_std` driver for the SSD1306 128x64 OLED display over I2C.
It supports the [Hazard3 async project](https://github.com/jorgeandrecastro/Hazard3)
on RISC-V and Embassy on ARM/Cortex-M. It is not limited to the Hazard3 core
in the Raspberry Pi Pico 2. The driver has been tested on the Pico 2 (RP2350)
and Pico (RP2040).

It provides a 1024-byte RAM framebuffer with graphics primitives
(pixels, lines, rectangles, bitmaps), text and numbers (5x7 font), and an
optimized page-by-page I2C flush (pages 0 through 7).

## Supported characters

| Category | Characters |
|---|---|
| Digits and letters | `0-9`, `A-Z` (lowercase `a-z` use the same glyphs) |
| Punctuation | `.` `,` `:` `;` `!` `?` `'` `"` `` ` `` |
| Grouping | `(` `)` `[` `]` `{` `}` `<` `>` |
| ASCII operators | `+` `-` `=` `*` `/` `\` `\|` `_` `^` `~` `%` |
| Symbols | `#` `@` `&` `$` |
| Math (Unicode) | `×` `÷` `±` `°` `≤` `≥` `≠` `≈` `√` `∞` `∫` `∂` `→` |
| Lowercase Greek (Unicode) | `α` `β` `λ` `θ` `μ` `π` `σ` `φ` `ω` |
| Uppercase Greek (Unicode) | `Δ` `Σ` `Ω` |

- ASCII characters are displayed with `draw_str(x, page, b"...")`.
- Unicode symbols are displayed with `draw_text(x, page, "...")`, or with `draw_char` and
  the constants from `font::` (`font::LAMBDA`, `font::THETA`, `font::DOT`...).
- Other uppercase Greek letters (`Π`, `Λ`, `Θ`, `Φ`...) are not currently supported.


## Backend selection

Choose one backend family for your application:

| Target family | Cargo feature | Time and synchronization dependencies |
|---|---|---|
| RISC-V | `riscv` (default) | `hazard3-time`, `hazard3-time-driver`, `hazard3-sync` |
| ARM / Cortex-M | `arm` | `embassy-time`, `embassy-sync` |

For Hazard3 async on RISC-V, use the default configuration:

```toml
[dependencies]
hazard3-ssd1306 = "0.8"
```

For Embassy on ARM, disable the default RISC-V features and enable `arm`:

```toml
[dependencies]
hazard3-ssd1306 = { version = "0.8", default-features = false, features = ["arm"] }
```

The `riscv` and `arm` features include the respective `time-riscv` /
`sync-riscv` and `time-arm` / `sync-arm` features. At least one time feature
is required. Features from the two families cannot be combined, including
individual time and synchronization features. Cargo features are additive, so
ensure no other dependency enables the default RISC-V features when using ARM.
The application must provide a time driver for the selected framework and an
I2C implementation of `embedded-hal-async`.

For example, check an ARM build with:

```sh
cargo check --target thumbv7em-none-eabihf --no-default-features --features arm
```

And a RISC-V build with:

```sh
cargo check --target riscv32imac-unknown-none-elf
```

The Rust library name is `hazard3_ssd1306` for both backends.

## Quick start

```rust
use hazard3_ssd1306::Ssd1306;

let mut oled = Ssd1306::new(i2c, 0x3C);
oled.init().await.unwrap();

oled.draw_rect(0, 0, 128, 64, true);
oled.draw_i16(0, 0, -1234);
oled.flush().await.unwrap();
```

## Examples

### Text, numbers, and symbols

```rust
use hazard3_ssd1306::Ssd1306;

let mut oled = Ssd1306::new(i2c, 0x3C);
oled.init().await.unwrap();

// ASCII text
oled.draw_str(0, 0, b"HELLO (WORLD)");

// Signed number combined with text
oled.draw_str(0, 1, b"TEMP: ");
oled.draw_i16(30, 1, -12);
oled.draw_str(45, 1, b"C");

// Additional characters
oled.draw_str(0, 2, b"[STATUS]=OK!");
oled.draw_str(0, 3, b"50% DONE <->");
oled.draw_str(0, 4, b"TEST: A,B,C");

// Math symbols and Greek letters (UTF-8)
oled.draw_text(0, 5, "λ=2π/θ  ΔT≤5°");
oled.draw_text(0, 6, "x≠0 → √x ≈ ∞");

// Border rectangle
oled.draw_rect(0, 0, 128, 64, true);

oled.flush().await.unwrap();
```

## Features

- `draw_pixel` / `draw_hline` / `draw_vline`
- `draw_rect` / `draw_filled_rect`
- `draw_bitmap` (1bpp, MSB on the left)
- `draw_char` / `draw_i16` / `draw_str` / `draw_text` (5x7 font: digits, letters, punctuation, math symbols, Greek)
- 1024-byte RAM framebuffer, optimized page-by-page flush
- Drawing is clipped to the screen edges (out-of-bounds coordinates never cause a panic)

## Architecture

```
src/
├── lib.rs          constants, documentation, re-exports
├── command.rs      SSD1306 opcodes and I2C control bytes
├── font.rs         glyph table, constants, ASCII/Unicode-to-glyph conversion
├── framebuffer.rs  FrameBuffer (RAM, independent of I2C) + draw_pixel
├── graphics.rs     lines, rectangles, bitmaps
├── text.rs         draw_char, draw_i16, draw_str, draw_text
└── driver.rs       Ssd1306<I>: new, init, flush, release
```

All drawing methods are implemented on `FrameBuffer`; `Ssd1306` dereferences
to it, so `oled.draw_rect(...)` works directly.

## 📋 Changelog

This project follows a pragmatic approach: each update adds useful functionality
while minimizing memory usage on the microcontroller.

**v0.8.0**: Select either Hazard3 async on RISC-V (default) or Embassy on ARM.

The full changelog for all versions is available in 👉 [CHANGELOG.md](CHANGELOG.md).

## 🛡️ License

Licensed under either of:

    MIT license (http://opensource.org/licenses/MIT)

    Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)

at your option.

## 🦅 About

Developed by Jorge Andre Castro.
