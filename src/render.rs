use crate::pet::{MarioPet, PetAction};
use crate::sprites::{
    COIN_FRAMES, COSTUMES, Costume, EFFECT_PALETTE, FIREBALL_FRAMES, GLYPH_BANG, GLYPH_HEART,
    GLYPH_NOTE, GLYPH_PLUS1, GLYPH_PLUS3, GLYPH_Z, MARIO_BLINK, MARIO_HOLD, MARIO_IDLE, MARIO_JUMP,
    MARIO_SIT, MARIO_SLEEP, MARIO_WALK_1, MARIO_WALK_2, MARIO_WAVE, PIPE_TOP, Q_BLOCK_ACTIVE,
    Q_BLOCK_USED, STAR_ITEM, sample_sprite,
};
use crate::win32::*;
use core::ffi::c_void;
use core::ptr;

#[derive(Copy, Clone)]
pub struct PetGeometry {
    pub scale: i32,
    pub win_w: i32,
    pub win_h: i32,
    pub ground_offset_y: i32,
}

pub fn compute_geometry(px_scale: i32, dpi: u32) -> PetGeometry {
    let dpi_mul = ((dpi as i32) + 48) / 96;
    let scale = (px_scale * dpi_mul.max(1)).clamp(2, 8);
    PetGeometry {
        scale,
        win_w: 26 * scale,
        win_h: 60 * scale,
        ground_offset_y: 57 * scale,
    }
}

fn draw_sprite_clipped_16x16(
    pixels: &mut [u32],
    w: i32,
    h: i32,
    sprite: &[u64; 16],
    palette: &[u32; 8],
    ox: i32,
    oy: i32,
    scale: i32,
    flip_x: bool,
    max_y: i32,
) {
    let y_limit = h.min(max_y);
    for sy in 0..16usize {
        for sx in 0..16usize {
            let idx = sample_sprite(sprite, sx, sy, flip_x) as usize;
            if idx == 0 {
                continue;
            }
            let col = palette[idx];
            let px0 = ox + (sx as i32) * scale;
            let py0 = oy + (sy as i32) * scale;
            for dy in 0..scale {
                let py = py0 + dy;
                if py < 0 || py >= y_limit {
                    continue;
                }
                let row_off = (py * w) as usize;
                for dx in 0..scale {
                    let px = px0 + dx;
                    if px >= 0 && px < w {
                        pixels[row_off + px as usize] = col;
                    }
                }
            }
        }
    }
}

fn draw_shadow_ellipse(pixels: &mut [u32], w: i32, h: i32, cx: i32, cy: i32, rx: i32, ry: i32) {
    let rx2 = (rx * rx).max(1) as f32;
    let ry2 = (ry * ry).max(1) as f32;
    for py in (cy - ry).max(0)..=(cy + ry).min(h - 1) {
        let dy = (py - cy) as f32;
        let row_off = (py * w) as usize;
        for px in (cx - rx).max(0)..=(cx + rx).min(w - 1) {
            let dx = (px - cx) as f32;
            let d = (dx * dx) / rx2 + (dy * dy) / ry2;
            if d <= 1.0 {
                let alpha = ((1.0 - d) * 95.0) as u32;
                // Premultiplied black shadow (R=G=B=0)
                pixels[row_off + px as usize] = alpha << 24;
            }
        }
    }
}

fn draw_glyph_5x5(
    pixels: &mut [u32],
    w: i32,
    h: i32,
    glyph: u32,
    ox: i32,
    oy: i32,
    px_sz: i32,
    color: u32,
) {
    for row in 0..5usize {
        for col in 0..5usize {
            let bit = 24 - (row * 5 + col);
            if ((glyph >> bit) & 1) != 0 {
                fill_block(
                    pixels,
                    w,
                    h,
                    ox + (col as i32) * px_sz,
                    oy + (row as i32) * px_sz,
                    px_sz,
                    color,
                );
            }
        }
    }
}

fn draw_badge_7x5(
    pixels: &mut [u32],
    w: i32,
    h: i32,
    rows: &[u8; 5],
    ox: i32,
    oy: i32,
    px_sz: i32,
    color: u32,
) {
    for (row, &bits) in rows.iter().enumerate() {
        for col in 0..7usize {
            if ((bits >> (6 - col)) & 1) != 0 {
                fill_block(
                    pixels,
                    w,
                    h,
                    ox + (col as i32) * px_sz,
                    oy + (row as i32) * px_sz,
                    px_sz,
                    color,
                );
            }
        }
    }
}

fn draw_sparkle(pixels: &mut [u32], w: i32, h: i32, cx: i32, cy: i32, sz: i32, color: u32) {
    fill_rect(pixels, w, h, cx - sz, cy, sz * 3, sz, color);
    fill_rect(pixels, w, h, cx, cy - sz, sz, sz * 3, color);
}

#[inline]
fn fill_block(pixels: &mut [u32], w: i32, h: i32, x0: i32, y0: i32, sz: i32, color: u32) {
    fill_rect(pixels, w, h, x0, y0, sz, sz, color);
}

#[inline]
fn fill_rect(pixels: &mut [u32], w: i32, h: i32, x0: i32, y0: i32, rw: i32, rh: i32, color: u32) {
    for dy in 0..rh {
        let py = y0 + dy;
        if py < 0 || py >= h {
            continue;
        }
        let row_off = (py * w) as usize;
        for dx in 0..rw {
            let px = x0 + dx;
            if px >= 0 && px < w {
                pixels[row_off + px as usize] = color;
            }
        }
    }
}

/// Renders Mario and active props into a transient 32-bit premultiplied ARGB DIB
/// and commits via `UpdateLayeredWindow`, freeing all pixel memory immediately.
pub fn render_pet_window(
    hwnd: HWND,
    pet: &MarioPet,
    geom: &PetGeometry,
    costume_idx: u8,
    ground_y: i32,
) {
    let active_costume = if pet.star_ticks > 0 {
        ((costume_idx as u32 + pet.frame_counter / 2) % COSTUMES.len() as u32) as usize
    } else {
        (costume_idx as usize).min(COSTUMES.len() - 1)
    };
    let costume: &Costume = &COSTUMES[active_costume];
    let s = geom.scale;
    let w = geom.win_w;
    let h = geom.win_h;

    // Anchor window at ground_y during ground actions/local jumps so props stay stationary.
    let jump_limit = -(18 * s) as f32;
    let (win_y, local_jump_dy) = if !pet.dragging && pet.y >= (ground_y as f32 + jump_limit) {
        (ground_y, (pet.y - ground_y as f32) as i32)
    } else {
        (pet.y as i32, 0)
    };
    let win_x = pet.x as i32;

    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
    bmi.bmiHeader.biWidth = w;
    bmi.bmiHeader.biHeight = -h;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    unsafe {
        let screen_dc = GetDC(0);
        let mem_dc = CreateCompatibleDC(screen_dc);
        if mem_dc == 0 {
            ReleaseDC(0, screen_dc);
            return;
        }
        let mut bits_ptr: *mut c_void = ptr::null_mut();
        let hbm = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, 0, 0);
        if hbm == 0 || bits_ptr.is_null() {
            DeleteDC(mem_dc);
            ReleaseDC(0, screen_dc);
            return;
        }
        let old_bm = SelectObject(mem_dc, hbm);

        let pixels = core::slice::from_raw_parts_mut(bits_ptr as *mut u32, (w * h) as usize);
        pixels.fill(0);

        let sprite_ox = (w - 16 * s) / 2;
        let base_mario_oy = geom.ground_offset_y - 16 * s;
        let mut mario_oy = base_mario_oy + local_jump_dy;
        let mut mario_clip_y = h;
        let mut pipe_oy: Option<i32> = None;

        // Compute warp pipe and vertical clip when entering or exiting a pipe.
        let full_pipe_top = geom.ground_offset_y - 14 * s;
        match pet.action {
            PetAction::PipeEnter => {
                let t = pet.pipe_ticks as i32;
                if t <= 10 {
                    pipe_oy = Some(geom.ground_offset_y - (t * 14 * s) / 10);
                    mario_oy = base_mario_oy - (t * 14 * s) / 10;
                } else {
                    let slide = (t - 10).min(22);
                    pipe_oy = Some(full_pipe_top);
                    mario_oy = (full_pipe_top - 16 * s) + (slide * 18 * s) / 22;
                    mario_clip_y = full_pipe_top + 2 * s;
                }
            }
            PetAction::PipeExit => {
                let t = pet.pipe_ticks as i32;
                if t <= 18 {
                    pipe_oy = Some(full_pipe_top);
                    mario_oy = full_pipe_top - (t * 16 * s) / 18;
                    mario_clip_y = full_pipe_top + 2 * s;
                } else {
                    let sink = (t - 18).min(12);
                    pipe_oy = Some(full_pipe_top + (sink * 14 * s) / 12);
                    mario_oy = (full_pipe_top - 16 * s) + (sink * 14 * s) / 12;
                }
            }
            _ => {}
        }

        // Ground shadow when resting or jumping near the taskbar.
        if !pet.dragging && win_y == ground_y && pipe_oy.is_none() {
            let shadow_shrink = ((-local_jump_dy) / (3 * s)).min(3);
            draw_shadow_ellipse(
                pixels,
                w,
                h,
                w / 2,
                geom.ground_offset_y,
                (6 * s - shadow_shrink * s).max(2 * s),
                (2 * s).max(2),
            );
        }

        // Draw coin/star before the ? block so it emerges from behind the top edge.
        let block_y_base = 17 * s;
        if pet.coin_ticks > 0 {
            let age = 26 - (pet.coin_ticks as i32).min(26);
            let coin_y = (block_y_base - 8 * s) - (age * s / 2);
            if pet.block_is_star {
                draw_sprite_clipped_16x16(
                    pixels,
                    w,
                    h,
                    &STAR_ITEM,
                    &EFFECT_PALETTE,
                    sprite_ox,
                    coin_y.max(s),
                    s,
                    false,
                    h,
                );
            } else {
                let frame = ((pet.frame_counter / 2) as usize) % COIN_FRAMES.len();
                draw_sprite_clipped_16x16(
                    pixels,
                    w,
                    h,
                    &COIN_FRAMES[frame],
                    &COSTUMES[0].colors,
                    sprite_ox,
                    coin_y.max(s),
                    s,
                    false,
                    h,
                );
            }
            if age >= 5 && age <= 24 {
                let badge = if pet.block_is_star {
                    &GLYPH_PLUS3
                } else {
                    &GLYPH_PLUS1
                };
                draw_badge_7x5(
                    pixels,
                    w,
                    h,
                    badge,
                    sprite_ox + 15 * s,
                    (coin_y + 2 * s).max(2 * s),
                    (s / 2).max(1),
                    0xFFFF_FACC,
                );
            }
        }

        if pet.block_active {
            let bump = if pet.block_bump_ticks > 0 {
                let t = pet.block_bump_ticks as i32;
                -((4 - (t - 4).abs()) * s)
            } else {
                0
            };
            let blk = if pet.block_used {
                &Q_BLOCK_USED
            } else {
                &Q_BLOCK_ACTIVE
            };
            draw_sprite_clipped_16x16(
                pixels,
                w,
                h,
                blk,
                &COSTUMES[0].colors,
                sprite_ox,
                block_y_base + bump,
                s,
                false,
                h,
            );
        }

        let dance_bounce = if pet.action == PetAction::Dance {
            -((pet.frame_counter % 4) as i32 * s / 2)
        } else {
            0
        };

        let sprite = match pet.action {
            PetAction::Walk => match (pet.frame_counter / 4) % 4 {
                0 => &MARIO_WALK_1,
                2 => &MARIO_WALK_2,
                _ => &MARIO_IDLE,
            },
            PetAction::Dance => {
                if (pet.frame_counter / 2) % 2 == 0 {
                    &MARIO_WAVE
                } else {
                    &MARIO_WALK_1
                }
            }
            PetAction::Jump | PetAction::BlockRun | PetAction::Fall => &MARIO_JUMP,
            PetAction::Sit => &MARIO_SIT,
            PetAction::Sleep => &MARIO_SLEEP,
            PetAction::Wave | PetAction::PipeExit | PetAction::FireToss => {
                if (pet.frame_counter / 4) % 2 == 0 {
                    &MARIO_WAVE
                } else {
                    &MARIO_IDLE
                }
            }
            PetAction::Hold => {
                if (pet.frame_counter / 3) % 2 == 0 {
                    &MARIO_HOLD
                } else {
                    &MARIO_JUMP
                }
            }
            PetAction::Idle | PetAction::PipeEnter => {
                if (pet.frame_counter % 24) == 22 {
                    &MARIO_BLINK
                } else {
                    &MARIO_IDLE
                }
            }
        };

        draw_sprite_clipped_16x16(
            pixels,
            w,
            h,
            sprite,
            &costume.colors,
            sprite_ox,
            mario_oy + dance_bounce,
            s,
            !pet.facing_right,
            mario_clip_y,
        );

        // Draw warp pipe over Mario's clipped lower body so he disappears inside it.
        if let Some(py) = pipe_oy {
            draw_sprite_clipped_16x16(
                pixels,
                w,
                h,
                &PIPE_TOP,
                &EFFECT_PALETTE,
                sprite_ox,
                py,
                s,
                false,
                geom.ground_offset_y,
            );
        }

        if pet.fire_ticks > 0 {
            let ff = ((pet.frame_counter / 2) as usize) % FIREBALL_FRAMES.len();
            draw_sprite_clipped_16x16(
                pixels,
                w,
                h,
                &FIREBALL_FRAMES[ff],
                &EFFECT_PALETTE,
                sprite_ox + pet.fire_x as i32,
                base_mario_oy + pet.fire_y as i32,
                s,
                false,
                geom.ground_offset_y,
            );
        }

        if pet.star_ticks > 0 {
            let p = (pet.frame_counter % 6) as i32;
            let sp = (s / 2).max(1);
            draw_sparkle(
                pixels,
                w,
                h,
                sprite_ox - s + p * s,
                mario_oy + 2 * s,
                sp,
                0xFFFF_FACC,
            );
            draw_sparkle(
                pixels,
                w,
                h,
                sprite_ox + 15 * s - p * s,
                mario_oy + 12 * s,
                sp,
                0xFFF8_FAFC,
            );
        }

        let em_sz = (s / 2).max(1);
        if pet.action == PetAction::Sleep {
            let phase = (pet.frame_counter % 4) as i32;
            let zx = sprite_ox + 13 * s;
            let zy = mario_oy - 2 * s - phase * s;
            draw_glyph_5x5(pixels, w, h, GLYPH_Z, zx, zy, em_sz, 0xFFE2_E8F0);
            if phase >= 1 {
                draw_glyph_5x5(
                    pixels,
                    w,
                    h,
                    GLYPH_Z,
                    zx + 4 * s,
                    zy - 4 * s,
                    em_sz,
                    0xFF94_A3B8,
                );
            }
        } else if pet.action == PetAction::Dance {
            let bob = ((pet.frame_counter % 4) as i32) * s;
            draw_glyph_5x5(
                pixels,
                w,
                h,
                GLYPH_NOTE,
                sprite_ox + 14 * s,
                mario_oy - 4 * s - bob,
                em_sz,
                0xFF60_A5FA,
            );
        }

        if pet.heart_ticks > 0 {
            let rise = ((22 - pet.heart_ticks as i32) * s) / 3;
            draw_glyph_5x5(
                pixels,
                w,
                h,
                GLYPH_HEART,
                sprite_ox + s,
                mario_oy - 4 * s - rise,
                em_sz,
                0xFFFB_7185,
            );
        } else if pet.bang_ticks > 0 {
            draw_glyph_5x5(
                pixels,
                w,
                h,
                GLYPH_BANG,
                sprite_ox + 13 * s,
                mario_oy - 5 * s,
                em_sz,
                0xFFFA_CC15,
            );
        }

        let pt_dst = POINT { x: win_x, y: win_y };
        let size = SIZE { cx: w, cy: h };
        let pt_src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA,
        };

        UpdateLayeredWindow(
            hwnd, screen_dc, &pt_dst, &size, mem_dc, &pt_src, 0, &blend, ULW_ALPHA,
        );

        SelectObject(mem_dc, old_bm);
        DeleteObject(hbm);
        DeleteDC(mem_dc);
        ReleaseDC(0, screen_dc);
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct BubblePlacement {
    pub win_x: i32,
    pub win_y: i32,
    pub win_w: i32,
    pub win_h: i32,
    pub tail_on_top: bool,
    pub tail_x: i32,
}

#[derive(Default)]
pub struct BubbleCache {
    pub visible: bool,
    pub speech_id: u32,
    pub dpi: u32,
    pub tail_on_top: bool,
    pub tail_x: i32,
    pub win_x: i32,
    pub win_y: i32,
    pub win_w: i32,
    pub win_h: i32,
}

#[inline]
fn scale_dpi(v: i32, dpi: u32) -> i32 {
    ((v * (dpi.max(96) as i32)) + 48) / 96
}

pub fn compute_bubble_placement(
    pet: &MarioPet,
    geom: &PetGeometry,
    ground_y: i32,
    bounds: &RECT,
    box_w: i32,
    box_h: i32,
    tail_h: i32,
    shadow_px: i32,
    dpi: u32,
) -> BubblePlacement {
    let s = geom.scale;
    let jump_limit = -(18 * s) as f32;
    let (pet_win_y, local_jump_dy) = if !pet.dragging && pet.y >= (ground_y as f32 + jump_limit) {
        (ground_y, (pet.y - ground_y as f32) as i32)
    } else {
        (pet.y as i32, 0)
    };
    let pet_win_x = pet.x as i32;
    let mario_center_x = pet_win_x + geom.win_w / 2;
    let mario_oy = (geom.ground_offset_y - 16 * s) + local_jump_dy;
    let mario_head_y = pet_win_y + mario_oy;
    let mario_feet_y = mario_head_y + 16 * s;

    let mut anchor_top_y = mario_head_y - 8 * s;
    if pet.block_active {
        let block_top_y = pet_win_y + 13 * s;
        if block_top_y < anchor_top_y {
            anchor_top_y = block_top_y;
        }
    }

    let win_w = box_w + shadow_px;
    let win_h = box_h + tail_h + shadow_px;
    let gap = scale_dpi(4, dpi).max(3);

    let above_y = anchor_top_y - win_h - gap;
    let (win_y, tail_on_top) = if above_y >= bounds.top + 4 {
        (above_y, false)
    } else {
        let below_min = bounds.top + 4;
        let below_max = (bounds.bottom - win_h - 4).max(below_min);
        ((mario_feet_y + gap).clamp(below_min, below_max), true)
    };

    let min_x = bounds.left + 4;
    let max_x = (bounds.right - win_w - 4).max(min_x);
    let win_x = (mario_center_x - box_w / 2).clamp(min_x, max_x);

    let tail_margin = scale_dpi(14, dpi).max(12).min(box_w / 2);
    let tail_x = (mario_center_x - win_x).clamp(tail_margin, (box_w - tail_margin).max(tail_margin));

    BubblePlacement {
        win_x,
        win_y,
        win_w,
        win_h,
        tail_on_top,
        tail_x,
    }
}

/// Returns 0 = outside, 1 = border, 2 = interior for a rounded rectangle of `(box_w, box_h)`.
#[inline]
fn rounded_box_pixel(x: i32, y: i32, box_w: i32, box_h: i32, r: i32, border: i32) -> u8 {
    if x < 0 || x >= box_w || y < 0 || y >= box_h {
        return 0;
    }
    let dx = if x < r - 1 {
        (r - 1) - x
    } else if x > box_w - r {
        x - (box_w - r)
    } else {
        0
    };
    let dy = if y < r - 1 {
        (r - 1) - y
    } else if y > box_h - r {
        y - (box_h - r)
    } else {
        0
    };
    if dx > 0 && dy > 0 {
        let d2 = dx * dx + dy * dy;
        if d2 > r * r {
            return 0;
        }
        let inner_r = (r - border).max(0);
        if d2 > inner_r * inner_r {
            1
        } else {
            2
        }
    } else if x < border || x >= box_w - border || y < border || y >= box_h - border {
        1
    } else {
        2
    }
}

#[inline]
fn set_px_span(pixels: &mut [u32], w: i32, h: i32, x0: i32, x1: i32, py: i32, color: u32) {
    if py < 0 || py >= h {
        return;
    }
    let row = (py * w) as usize;
    let lo = x0.max(0);
    let hi = x1.min(w - 1);
    for px in lo..=hi {
        pixels[row + px as usize] = color;
    }
}

fn draw_bubble_graphic(
    pixels: &mut [u32],
    w: i32,
    h: i32,
    box_w: i32,
    box_h: i32,
    box_top: i32,
    tail_h: i32,
    tail_x: i32,
    tail_on_top: bool,
    border: i32,
    radius: i32,
    shadow_px: i32,
) {
    const COL_SHADOW: u32 = 0x3C00_0000;
    const COL_BORDER: u32 = 0xFF1E_161A;
    const COL_FILL: u32 = 0xFFFF_FDF5;
    const COL_SHADE: u32 = 0xFFEF_EBDC;

    // 1. Soft drop shadow underneath bubble box and tail.
    for y in 0..box_h {
        let sy = box_top + y + shadow_px;
        if sy < 0 || sy >= h {
            continue;
        }
        let row = (sy * w) as usize;
        for x in 0..box_w {
            if rounded_box_pixel(x, y, box_w, box_h, radius, border) != 0 {
                let sx = x + shadow_px;
                if sx >= 0 && sx < w {
                    pixels[row + sx as usize] = COL_SHADOW;
                }
            }
        }
    }
    for t in 0..tail_h {
        let (py, hw) = if tail_on_top {
            (t + shadow_px, t)
        } else {
            (box_top + box_h + t + shadow_px, (tail_h - 1 - t).max(0))
        };
        set_px_span(
            pixels,
            w,
            h,
            tail_x - hw - border + 1 + shadow_px,
            tail_x + hw + border - 1 + shadow_px,
            py,
            COL_SHADOW,
        );
    }

    // 2. Main rounded bubble body.
    let shade_y = box_h - border - (border / 2).max(1);
    for y in 0..box_h {
        let py = box_top + y;
        if py < 0 || py >= h {
            continue;
        }
        let row = (py * w) as usize;
        for x in 0..box_w {
            let kind = rounded_box_pixel(x, y, box_w, box_h, radius, border);
            if kind == 1 {
                pixels[row + x as usize] = COL_BORDER;
            } else if kind == 2 {
                pixels[row + x as usize] = if y >= shade_y { COL_SHADE } else { COL_FILL };
            }
        }
    }

    // 3. Pointer tail connecting cleanly into the bubble interior.
    let mouth_hw = (tail_h - 1).max(1);
    if tail_on_top {
        for by in box_top..(box_top + border) {
            set_px_span(
                pixels,
                w,
                h,
                tail_x - mouth_hw + 1,
                tail_x + mouth_hw - 1,
                by,
                COL_FILL,
            );
        }
        for t in 0..tail_h {
            let py = t;
            let hw = t;
            if t == 0 {
                let half_tip = (border / 2).max(1);
                set_px_span(pixels, w, h, tail_x - half_tip, tail_x + half_tip, py, COL_BORDER);
            } else {
                set_px_span(
                    pixels,
                    w,
                    h,
                    tail_x - hw - border + 1,
                    tail_x + hw + border - 1,
                    py,
                    COL_BORDER,
                );
                if hw >= 1 {
                    set_px_span(pixels, w, h, tail_x - hw + 1, tail_x + hw - 1, py, COL_FILL);
                }
            }
        }
    } else {
        for by in (box_top + box_h - border)..(box_top + box_h) {
            set_px_span(
                pixels,
                w,
                h,
                tail_x - mouth_hw + 1,
                tail_x + mouth_hw - 1,
                by,
                COL_FILL,
            );
        }
        for t in 0..tail_h {
            let py = box_top + box_h + t;
            let hw = (tail_h - 1 - t).max(0);
            if t == tail_h - 1 {
                let half_tip = (border / 2).max(1);
                set_px_span(pixels, w, h, tail_x - half_tip, tail_x + half_tip, py, COL_BORDER);
            } else {
                set_px_span(
                    pixels,
                    w,
                    h,
                    tail_x - hw - border + 1,
                    tail_x + hw + border - 1,
                    py,
                    COL_BORDER,
                );
                if hw >= 1 {
                    set_px_span(pixels, w, h, tail_x - hw + 1, tail_x + hw - 1, py, COL_FILL);
                }
            }
        }
    }
}

pub fn update_speech_bubble(
    bubble_hwnd: HWND,
    cache: &mut BubbleCache,
    pet: &MarioPet,
    geom: &PetGeometry,
    ground_y: i32,
    bounds: &RECT,
    dpi: u32,
    visible: bool,
    topmost: bool,
) {
    if bubble_hwnd == 0 {
        return;
    }

    let Some(text) = (if visible && pet.speech_ticks > 0 {
        pet.speech_text
    } else {
        None
    }) else {
        if cache.visible {
            unsafe { ShowWindow(bubble_hwnd, SW_HIDE) };
            cache.visible = false;
        }
        return;
    };

    let pad_x = scale_dpi(10, dpi).max(8);
    let pad_y = scale_dpi(6, dpi).max(5);
    let border = scale_dpi(2, dpi).max(2);
    let tail_h = scale_dpi(7, dpi).max(6);
    let shadow_px = scale_dpi(2, dpi).max(2);
    let radius = scale_dpi(5, dpi).max(4);
    let max_text_w = scale_dpi(210, dpi).max(140);

    // Fast path: if text & DPI didn't change and bubble is already shown, check if only position moved.
    if cache.visible && cache.speech_id == pet.speech_id && cache.dpi == dpi && cache.win_w > 0 {
        let box_w = cache.win_w - shadow_px;
        let box_h = cache.win_h - tail_h - shadow_px;
        let place = compute_bubble_placement(
            pet, geom, ground_y, bounds, box_w, box_h, tail_h, shadow_px, dpi,
        );
        let tail_shifted =
            place.tail_on_top != cache.tail_on_top || (place.tail_x - cache.tail_x).abs() > 2;
        if !tail_shifted {
            if place.win_x != cache.win_x || place.win_y != cache.win_y {
                unsafe {
                    SetWindowPos(
                        bubble_hwnd,
                        0,
                        place.win_x,
                        place.win_y,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
                cache.win_x = place.win_x;
                cache.win_y = place.win_y;
            }
            return;
        }
    }

    let mut txt_w = [0u16; 192];
    let txt_len = encode_utf16(text, &mut txt_w);
    if txt_len == 0 {
        return;
    }

    let mut font_name = [0u16; 16];
    encode_utf16("Segoe UI", &mut font_name);

    unsafe {
        let screen_dc = GetDC(0);
        let mem_dc = CreateCompatibleDC(screen_dc);
        if mem_dc == 0 {
            ReleaseDC(0, screen_dc);
            return;
        }

        let font = CreateFontW(
            -scale_dpi(13, dpi).max(11),
            0,
            0,
            0,
            FW_SEMIBOLD,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            DEFAULT_PITCH | FF_DONTCARE,
            font_name.as_ptr(),
        );
        let old_font = if font != 0 { SelectObject(mem_dc, font) } else { 0 };

        let mut calc_rc = RECT {
            left: 0,
            top: 0,
            right: max_text_w,
            bottom: 0,
        };
        DrawTextW(
            mem_dc,
            txt_w.as_ptr(),
            txt_len as i32,
            &mut calc_rc,
            DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX,
        );

        let text_w = calc_rc.right.min(max_text_w).max(scale_dpi(28, dpi));
        let text_h = calc_rc.bottom.max(scale_dpi(15, dpi));
        let box_w = text_w + pad_x * 2 + border * 2;
        let box_h = text_h + pad_y * 2 + border * 2;

        let place = compute_bubble_placement(
            pet, geom, ground_y, bounds, box_w, box_h, tail_h, shadow_px, dpi,
        );

        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
        bmi.bmiHeader.biWidth = place.win_w;
        bmi.bmiHeader.biHeight = -place.win_h;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;

        let mut bits_ptr: *mut c_void = ptr::null_mut();
        let hbm = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, 0, 0);
        if hbm != 0 && !bits_ptr.is_null() {
            let old_bm = SelectObject(mem_dc, hbm);
            let pixels = core::slice::from_raw_parts_mut(
                bits_ptr as *mut u32,
                (place.win_w * place.win_h) as usize,
            );
            pixels.fill(0);

            let box_top = if place.tail_on_top { tail_h } else { 0 };
            draw_bubble_graphic(
                pixels,
                place.win_w,
                place.win_h,
                box_w,
                box_h,
                box_top,
                tail_h,
                place.tail_x,
                place.tail_on_top,
                border,
                radius,
                shadow_px,
            );

            let tx0 = border + pad_x;
            let ty0 = box_top + border + pad_y;
            let mut draw_rc = RECT {
                left: tx0,
                top: ty0,
                right: tx0 + text_w + 4,
                bottom: ty0 + text_h + 2,
            };
            SetBkMode(mem_dc, TRANSPARENT);
            SetTextColor(mem_dc, 0x001A_161E);
            DrawTextW(
                mem_dc,
                txt_w.as_ptr(),
                txt_len as i32,
                &mut draw_rc,
                DT_LEFT | DT_WORDBREAK | DT_NOPREFIX,
            );
            GdiFlush();

            // Restore alpha=0xFF for the interior text area cleared by GDI DrawTextW.
            let ix0 = (tx0 - 2).max(border);
            let ix1 = (tx0 + text_w + 4).min(box_w - border);
            let iy0 = (ty0 - 2).max(box_top + border);
            let iy1 = (ty0 + text_h + 2).min(box_top + box_h - border);
            for py in iy0..iy1 {
                let row = (py * place.win_w) as usize;
                for px in ix0..ix1 {
                    pixels[row + px as usize] |= 0xFF00_0000;
                }
            }

            let pt_dst = POINT {
                x: place.win_x,
                y: place.win_y,
            };
            let size = SIZE {
                cx: place.win_w,
                cy: place.win_h,
            };
            let pt_src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA,
            };

            UpdateLayeredWindow(
                bubble_hwnd,
                screen_dc,
                &pt_dst,
                &size,
                mem_dc,
                &pt_src,
                0,
                &blend,
                ULW_ALPHA,
            );

            SetWindowPos(
                bubble_hwnd,
                if topmost { HWND_TOPMOST } else { HWND_NOTOPMOST },
                0,
                0,
                0,
                0,
                SWP_NOMOVE
                    | SWP_NOSIZE
                    | SWP_NOACTIVATE
                    | if cache.visible { 0 } else { SWP_SHOWWINDOW },
            );

            cache.visible = true;
            cache.speech_id = pet.speech_id;
            cache.dpi = dpi;
            cache.tail_on_top = place.tail_on_top;
            cache.tail_x = place.tail_x;
            cache.win_x = place.win_x;
            cache.win_y = place.win_y;
            cache.win_w = place.win_w;
            cache.win_h = place.win_h;

            SelectObject(mem_dc, old_bm);
            DeleteObject(hbm);
        }

        if old_font != 0 {
            SelectObject(mem_dc, old_font);
        }
        if font != 0 {
            DeleteObject(font);
        }
        DeleteDC(mem_dc);
        ReleaseDC(0, screen_dc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubble_flips_below_when_mario_lifted_near_top_and_clamps_sides() {
        let geom = compute_geometry(3, 96);
        let bounds = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        };
        let mut pet = MarioPet::new(200, 1032 - geom.ground_offset_y);

        // Normal position at taskbar -> bubble sits above Mario with downward tail.
        let p_bottom = compute_bubble_placement(&pet, &geom, 1032 - geom.ground_offset_y, &bounds, 180, 42, 7, 2, 96);
        assert!(!p_bottom.tail_on_top);
        assert!(p_bottom.win_y >= 0);

        // Dragged high up near top of screen -> bubble flips below Mario with upward tail!
        pet.dragging = true;
        pet.y = -110.0; // Mario's head near top edge of screen (y = -110 + 123 = 13)
        let p_top = compute_bubble_placement(&pet, &geom, 1032 - geom.ground_offset_y, &bounds, 180, 42, 7, 2, 96);
        assert!(p_top.tail_on_top);
        assert!(p_top.win_y >= 13 + 48);

        // Near right edge of screen -> bubble clamps inside screen bounds while tail stays within box.
        pet.x = 1840.0;
        let p_right = compute_bubble_placement(&pet, &geom, 1032 - geom.ground_offset_y, &bounds, 180, 42, 7, 2, 96);
        assert!(p_right.win_x + p_right.win_w <= bounds.right - 4);
        assert!(p_right.tail_x >= 14 && p_right.tail_x <= 180 - 14);
    }
}
