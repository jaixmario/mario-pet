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
