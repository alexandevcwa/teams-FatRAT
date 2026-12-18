/// Maps a single ASCII glyph from our pixel-art sprite matrices to premultiplied 32-bit `0xAARRGGBB`.
#[inline]
pub const fn glyph_to_argb(ch: u8) -> u32 {
    match ch {
        b'.' | b' ' => 0x0000_0000, // Fully transparent
        b'_' => 0x5500_0000,        // Premultiplied soft ground shadow (alpha=0x55, RGB=0)
        b'#' => 0xFF1A_1C2C,        // Crisp dark pixel-art outline
        b'D' => 0xFF47_5263,        // Deep slate-grey fur shadow
        b'G' => 0xFF6E_7E91,        // Mid chubby rat grey fur
        b'L' => 0xFF99_ACBF,        // Light grey fur highlight (round back & cheeks)
        b'B' => 0xFFED_E4D8,        // Big creamy-white chubby belly
        b'P' => 0xFFF4_8FA2,        // Pink ears, snout nose, paws, and thick tail
        b'R' => 0xFFC8_5A73,        // Deep rose-pink shading on tail & inner ear
        b'E' => 0xFF11_131A,        // Glossy dark eye
        b'W' => 0xFFFF_FFFF,        // Eye specular shine & white whiskers
        b'Y' => 0xFFFF_CE47,        // Cheddar cheese yellow
        b'O' => 0xFFE0_8722,        // Cheddar cheese holes / crust
        _ => 0x0000_0000,
    }
}
