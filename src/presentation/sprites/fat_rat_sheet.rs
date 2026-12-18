use crate::domain::rat::{Facing, RatActivity};
use crate::presentation::sprites::palette::glyph_to_argb;

pub const BASE_SPRITE_WIDTH: u32 = 32;
pub const BASE_SPRITE_HEIGHT: u32 = 24;

pub type SpriteFrame = [&'static str; BASE_SPRITE_HEIGHT as usize];

/// Returns scaled pixel dimensions `(width, height)` for a given integer scale factor.
pub const fn sprite_dimensions(scale: u32) -> (u32, u32) {
    let s = if scale < 1 { 1 } else { scale };
    (BASE_SPRITE_WIDTH * s, BASE_SPRITE_HEIGHT * s)
}

// ============================================================================
// 32x24 PIXEL-ART FAT RAT SPRITE SHEET (Facing::Right by default)
// Every row has exact length 32.
// ============================================================================

/// 4-frame waddling walk cycle of a very round, chubby pixel-art rat.
pub const WALK_FRAMES: [SpriteFrame; 4] = [
    // Walk Frame 0: Wide waddle stride A, tail curved high
    [
        "................................",
        "..##..................###.###...",
        ".#PP#................#PPP#PPP#..",
        "#PR#.......########..#PRP#PRP#..",
        "#PP#.....##LLLLLLLL###PP###PP#..",
        ".#PR#...#LLLLGGGGGGLLL#######...",
        "..#PP#.#LLLGGGGGGGGGGLLGGGGG##..",
        "...#PR##LLGGGGGGGGGGGGGGGGGGGL#.",
        "....#PP#LGGGGGGGGGGGGGGGGGWEGGL#",
        ".....#R#DGGGGGGGGGGGGGGGGGEEGGGL",
        "......##DGGGGGGGGGGGGGGGGGGGGGGP",
        "......#DDGGGGGGGGGGGGGGGLLLLGGPP",
        "......#DDGGGGGBBBBBBBGGGLLLLW#..",
        "......#DDDGGGBBBBBBBBBBBGGGG##..",
        ".......#DDDGBBBBBBBBBBBBBGGW#...",
        ".......#DDDDGBBBBBBBBBBBBGG#....",
        "........##DDDGBBBBBBBBBBBG#.....",
        ".........#PP##BBBBBBBBBB##PP#...",
        "........#PRPP#####BB#####PRPP#..",
        "........#####....####....#####..",
        "......____________________......",
        "................................",
        "................................",
        "................................",
    ],
    // Walk Frame 1: Chubby belly bounce up, paws tucked mid-step, tail mid-wave
    [
        "................................",
        "......................###.###...",
        ".....................#PPP#PPP#..",
        ".###.......########..#PRP#PRP#..",
        "#PPP#....##LLLLLLLL###PP###PP#..",
        "#PR#....#LLLLGGGGGGLLL#######...",
        ".#PP#..#LLLGGGGGGGGGGLLGGGGG##..",
        "..#PR#.##LLGGGGGGGGGGGGGGGGGGL#.",
        "...#PP##LGGGGGGGGGGGGGGGGGWEGGL#",
        "....#PR#DGGGGGGGGGGGGGGGGGEEGGGL",
        ".....#P#DGGGGGGGGGGGGGGGGGGGGGGP",
        ".....###DDGGGGGGGGGGGGGGLLLLGGPP",
        "......#DDGGGGGBBBBBBBGGGLLLLW#..",
        "......#DDDGGGBBBBBBBBBBBGGGG##..",
        ".......#DDDGBBBBBBBBBBBBBGGW#...",
        ".......#DDDDGBBBBBBBBBBBBGG#....",
        "........##DDDGBBBBBBBBBBBG#.....",
        "..........###BBBBBBBBBBBB##.....",
        "..........#PP####BBBB###PP#.....",
        ".........#PRPP#..####..#PRPP#...",
        ".........#####..........#####...",
        ".......___________________......",
        "................................",
        "................................",
    ],
    // Walk Frame 2: Wide waddle stride B, tail dipped low, whiskers flicked
    [
        "................................",
        "......................###.###...",
        ".....................#PPP#PPP#..",
        "...........########..#PRP#PRP#..",
        ".........##LLLLLLLL###PP###PP#..",
        "........#LLLLGGGGGGLLL#######...",
        ".......#LLLGGGGGGGGGGLLGGGGG##..",
        "......##LLGGGGGGGGGGGGGGGGGGGL#.",
        "..####.#LGGGGGGGGGGGGGGGGGWEGGL#",
        ".#PPPP##DGGGGGGGGGGGGGGGGGEEGGGL",
        "#PR##PP#DGGGGGGGGGGGGGGGGGGGGGGP",
        "#PP..#R#DDGGGGGGGGGGGGGGLLLLGGPP",
        ".#PR..##DDGGGGBBBBBBBGGGLLLLGG#.",
        "..#PP..#DDDGGGBBBBBBBBBBBGGW##..",
        "...####.#DDDGBBBBBBBBBBBBBGG#...",
        "........#DDDDGBBBBBBBBBBBBGGW#..",
        "........##DDDGBBBBBBBBBBBG##....",
        "........#PP###BBBBBBBBBB###PP#..",
        ".......#PRPP#...######...#PRPP#.",
        ".......#####.............#####..",
        "......____________________......",
        "................................",
        "................................",
        "................................",
    ],
    // Walk Frame 3: Belly squash low, feet gathering, tail rising
    [
        "................................",
        "......................###.###...",
        ".....................#PPP#PPP#..",
        "...##......########..#PRP#PRP#..",
        "..#PP#...##LLLLLLLL###PP###PP#..",
        ".#PR#...#LLLLGGGGGGLLL#######...",
        ".#PP#..#LLLGGGGGGGGGGLLGGGGG##..",
        "..#PR#.##LLGGGGGGGGGGGGGGGGGGL#.",
        "...#PP##LGGGGGGGGGGGGGGGGGWEGGL#",
        "....#PR#DGGGGGGGGGGGGGGGGGEEGGGL",
        ".....#P#DGGGGGGGGGGGGGGGGGGGGGGP",
        "......##DDGGGGGGGGGGGGGGLLLLGGPP",
        "......#DDGGGGGBBBBBBBGGGLLLLW#..",
        "......#DDDGGGBBBBBBBBBBBGGGG##..",
        "......#DDDDGBBBBBBBBBBBBBBGG#...",
        ".......#DDDDGBBBBBBBBBBBBBGW#...",
        ".......##DDDDGBBBBBBBBBBBGG#....",
        ".........##PP##BBBBBBBB##PP#....",
        ".........#PRPP##########PRPP#...",
        ".........#####..........#####...",
        "......____________________......",
        "................................",
        "................................",
        "................................",
    ],
];

/// 2-frame sniffing animation (ears perked, nose & whiskers twitching upward).
pub const SNIFF_FRAMES: [SpriteFrame; 2] = [
    [
        "................................",
        ".....................###.###....",
        "....................#PPP#PPP#...",
        "..##.......########.#PRP#PRP#...",
        ".#PP#....##LLLLLLLL##PP###PP#...",
        ".#PR#...#LLLLGGGGGGLL#######....",
        "..#PP#.#LLLGGGGGGGGGGLLGGGGG##..",
        "...#PR##LLGGGGGGGGGGGGGGGGGGGL#.",
        "....#PP#LGGGGGGGGGGGGGGGGGWEGGL#",
        ".....#R#DGGGGGGGGGGGGGGGGGEEGGPP",
        "......##DGGGGGGGGGGGGGGGGGGGGGPP",
        "......#DDGGGGGGGGGGGGGGGLLLLW##.",
        "......#DDGGGGGBBBBBBBGGGLLLLG#..",
        "......#DDDGGGBBBBBBBBBBBGGGGW#..",
        ".......#DDDGBBBBBBBBBBBBBGG##...",
        ".......#DDDDGBBBBBBBBBBBBGG#....",
        "........##DDDGBBBBBBBBBBBG#.....",
        ".........#PP##BBBBBBBBBB##PP#...",
        "........#PRPP#####BB#####PRPP#..",
        "........#####....####....#####..",
        "......____________________......",
        "................................",
        "................................",
        "................................",
    ],
    [
        ".....................###.###....",
        "....................#PPP#PPP#...",
        "....................#PRP#PRP#...",
        "...##......########..#PP#PP#....",
        "..#PP#...##LLLLLLLL###PP#PP##...",
        "..#PR#..#LLLLGGGGGGLLL#######W..",
        "...#PP##LLLGGGGGGGGGGLLGGGGGG##.",
        "....#PR#LLGGGGGGGGGGGGGGGGGGGPP#",
        ".....#P#LGGGGGGGGGGGGGGGGGWEGPPP",
        ".....#R#DGGGGGGGGGGGGGGGGGEEGG##",
        "......##DGGGGGGGGGGGGGGGGGGGGW#.",
        "......#DDGGGGGGGGGGGGGGGLLLLG#..",
        "......#DDGGGGGBBBBBBBGGGLLLLW#..",
        "......#DDDGGGBBBBBBBBBBBGGGG#...",
        ".......#DDDGBBBBBBBBBBBBBGG#....",
        ".......#DDDDGBBBBBBBBBBBBGG#....",
        "........##DDDGBBBBBBBBBBBG#.....",
        ".........#PP##BBBBBBBBBB##PP#...",
        "........#PRPP#####BB#####PRPP#..",
        "........#####....####....#####..",
        "......____________________......",
        "................................",
        "................................",
        "................................",
    ],
];

/// 3-frame sitting & munching cheddar cheese animation (Gus-Gus style upright fat rat!).
pub const CHEESE_FRAMES: [SpriteFrame; 3] = [
    // Cheese Frame 0: Sitting upright holding a big wedge of Swiss/cheddar cheese
    [
        "................................",
        "...........###...###............",
        "..........#PPP#.#PPP#...........",
        "..........#PRP###PRP#...........",
        "..........#PP#LLL#PP#...........",
        "...........##LLLLL##............",
        "..........#LLGGGGGGLL#..........",
        ".........#LLGGGGWEGGLL#.........",
        ".........#LGGGGGEEGGGGL#........",
        ".........#LGGGGGGGGGGGPP........",
        "........#DGGGGGGGGGGGLL#..####..",
        "........#DGGGGBBBBBGGLL#.#YYYY#.",
        "...##..#DDGGGBBBBBBBGPPP##YOOYY#",
        "..#PP#.#DDGGBBBBBBBBBGPP#YYYYYY#",
        ".#PR#..#DDGBBBBBBBBBBBG##YYOYYY#",
        ".#PP#..#DDGBBBBBBBBBBBGG########",
        "..#PR#.#DDDGBBBBBBBBBBBG#.......",
        "...#PP##DDDGBBBBBBBBBBBG#.......",
        "....#PR#DDDDGBBBBBBBBBGG#.......",
        ".....###PP###BBBBBBBB###PP#.....",
        "......#PRPP############PRPP#....",
        "......#####____________#####....",
        "................................",
        "................................",
    ],
    // Cheese Frame 1: Big chomp into cheese + chubby cheeks + flying yellow cheese crumbs!
    [
        "................................",
        "...........###...###............",
        "..........#PPP#.#PPP#...........",
        "..........#PRP###PRP#...........",
        "..........#PP#LLL#PP#...........",
        "...........##LLLLL##............",
        "..........#LLGGGGGGLL#..........",
        ".........#LLGGGGWEGGLL#....Y....",
        ".........#LGGGGGEEGGGGLL#.......",
        ".........#LGGGGGGGLLLGGPP.Y.....",
        "........#DGGGGGGGGLLLLL#..###...",
        "........#DGGGGBBBBBGGLL#.#YYY#..",
        "...##..#DDGGGBBBBBBBGPPP##OOYY#.",
        "..#PP#.#DDGGBBBBBBBBBGPP#..YYY#.",
        ".#PR#..#DDGBBBBBBBBBBBG##..OYY#.",
        "..#PP#.#DDGBBBBBBBBBBBGG#######.",
        "...#PR##DDDGBBBBBBBBBBBG#..Y....",
        "....#PP#DDDGBBBBBBBBBBBG#.......",
        ".....#R#DDDDGBBBBBBBBBGG#.......",
        ".....###PP###BBBBBBBB###PP#.....",
        "......#PRPP############PRPP#....",
        "......#####____________#####....",
        "................................",
        "................................",
    ],
    // Cheese Frame 2: Happy chew with puffed cheeks & tail wag
    [
        "................................",
        "...........###...###............",
        "..........#PPP#.#PPP#...........",
        "..........#PRP###PRP#...........",
        "..........#PP#LLL#PP#...........",
        "...........##LLLLL##............",
        "..........#LLGGGGGGLL#..........",
        ".........#LLGGGGWEGGLL#.........",
        ".........#LGGGGGEEGGGGLL#.......",
        "........#LLGGGGGGGLLLLGPP.......",
        "........#DGGGGGGGGLLLLL#...##...",
        "........#DGGGGBBBBBGGLL#..#YY#..",
        "..##...#DDGGGBBBBBBBGPPP#.#OYY#.",
        ".#PP#..#DDGGBBBBBBBBBGPP#.#YYY#.",
        "#PR#...#DDGBBBBBBBBBBBG##..###..",
        "#PP#...#DDGBBBBBBBBBBBGG#.......",
        ".#PR#..#DDDGBBBBBBBBBBBG#.......",
        "..#PP#.#DDDGBBBBBBBBBBBG#.......",
        "...#PR##DDDDGBBBBBBBBBGG#.......",
        "....####PP###BBBBBBBB###PP#.....",
        "......#PRPP############PRPP#....",
        "......#####____________#####....",
        "................................",
        "................................",
    ],
];

/// Selects the active `SpriteFrame` for a given `RatActivity` and frame index.
pub fn select_frame(activity: RatActivity, frame_index: usize) -> &'static SpriteFrame {
    match activity {
        RatActivity::Walking => &WALK_FRAMES[frame_index % WALK_FRAMES.len()],
        RatActivity::Sniffing => &SNIFF_FRAMES[frame_index % SNIFF_FRAMES.len()],
        RatActivity::EatingCheese => &CHEESE_FRAMES[frame_index % CHEESE_FRAMES.len()],
    }
}

/// Blits the scaled pixel-art fat rat into a destination `u32` (`0xAARRGGBB`) canvas buffer.
/// Supports integer nearest-neighbor scaling and automatic horizontal mirroring (`Facing::Left`).
#[allow(clippy::too_many_arguments)]
pub fn blit_rat_onto_canvas(
    canvas: &mut [u32],
    canvas_width: u32,
    canvas_height: u32,
    dest_x: i32,
    dest_y: i32,
    scale: u32,
    facing: Facing,
    activity: RatActivity,
    frame_index: usize,
) {
    let scale = scale.max(1);
    let frame = select_frame(activity, frame_index);

    for (row_idx, row_str) in frame.iter().enumerate() {
        let bytes = row_str.as_bytes();
        for col_idx in 0..(BASE_SPRITE_WIDTH as usize) {
            let src_col = match facing {
                Facing::Right => col_idx,
                Facing::Left => (BASE_SPRITE_WIDTH as usize - 1) - col_idx,
            };
            let glyph = bytes.get(src_col).copied().unwrap_or(b'.');
            let argb = glyph_to_argb(glyph);
            if argb == 0 {
                continue;
            }

            let base_px_x = dest_x + (col_idx as i32) * (scale as i32);
            let base_px_y = dest_y + (row_idx as i32) * (scale as i32);

            for dy in 0..(scale as i32) {
                let py = base_px_y + dy;
                if py < 0 || py >= canvas_height as i32 {
                    continue;
                }
                let row_offset = (py as usize) * (canvas_width as usize);
                for dx in 0..(scale as i32) {
                    let px = base_px_x + dx;
                    if px < 0 || px >= canvas_width as i32 {
                        continue;
                    }
                    canvas[row_offset + (px as usize)] = argb;
                }
            }
        }
    }
}

/// Renders a standalone `(scaled_w * scaled_h)` ARGB buffer containing only the scaled fat rat.
pub fn render_scaled_rat(
    scale: u32,
    facing: Facing,
    activity: RatActivity,
    frame_index: usize,
) -> (u32, u32, Vec<u32>) {
    let (w, h) = sprite_dimensions(scale);
    let mut buf = vec![0u32; (w * h) as usize];
    blit_rat_onto_canvas(&mut buf, w, h, 0, 0, scale, facing, activity, frame_index);
    (w, h, buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_sprite_frames_have_exact_32x24_dimensions() {
        for (idx, frame) in WALK_FRAMES.iter().enumerate() {
            assert_eq!(frame.len(), BASE_SPRITE_HEIGHT as usize);
            for (r, row) in frame.iter().enumerate() {
                assert_eq!(
                    row.len(),
                    BASE_SPRITE_WIDTH as usize,
                    "WALK_FRAMES[{idx}] row {r} has length {}",
                    row.len()
                );
            }
        }
        for (idx, frame) in SNIFF_FRAMES.iter().enumerate() {
            for (r, row) in frame.iter().enumerate() {
                assert_eq!(
                    row.len(),
                    BASE_SPRITE_WIDTH as usize,
                    "SNIFF_FRAMES[{idx}] row {r} has length {}",
                    row.len()
                );
            }
        }
        for (idx, frame) in CHEESE_FRAMES.iter().enumerate() {
            for (r, row) in frame.iter().enumerate() {
                assert_eq!(
                    row.len(),
                    BASE_SPRITE_WIDTH as usize,
                    "CHEESE_FRAMES[{idx}] row {r} has length {}",
                    row.len()
                );
            }
        }
    }

    #[test]
    fn renders_non_empty_scaled_and_flipped_buffers() {
        let (w, h, right_buf) = render_scaled_rat(4, Facing::Right, RatActivity::Walking, 0);
        let (_, _, left_buf) = render_scaled_rat(4, Facing::Left, RatActivity::Walking, 0);
        assert_eq!((w, h), (128, 96));
        assert!(right_buf.iter().any(|&px| px != 0));
        assert_ne!(
            right_buf, left_buf,
            "Horizontal flip must mirror the sprite"
        );
    }
}
