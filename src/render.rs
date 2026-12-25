use crate::pet::{MarioPet, PetAction};
use crate::sprites::{
    COIN_FRAMES, COSTUMES, Costume, GLYPH_PLUS1, GLYPH_Z, MARIO_BLINK, MARIO_HOLD, MARIO_IDLE,
    MARIO_JUMP, MARIO_SIT, MARIO_SLEEP, MARIO_WALK_1, MARIO_WALK_2, MARIO_WAVE, Q_BLOCK_ACTIVE,
    Q_BLOCK_USED, sample_sprite,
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

fn draw_sprite_16x16(
    pixels: &mut [u32],
    w: i32,
    h: i32,
    sprite: &[u64; 16],
    palette: &[u32; 8],
    ox: i32,
    oy: i32,
    scale: i32,
    flip_x: bool,
) {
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
                if py < 0 || py >= h {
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

fn draw_z_bubble(pixels: &mut [u32], w: i32, h: i32, ox: i32, oy: i32, px_sz: i32, color: u32) {
    for row in 0..5usize {
        for col in 0..5usize {
            let bit = 24 - (row * 5 + col);
            if ((GLYPH_Z >> bit) & 1) != 0 {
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

fn draw_plus1(pixels: &mut [u32], w: i32, h: i32, ox: i32, oy: i32, px_sz: i32, color: u32) {
    for (row, &bits) in GLYPH_PLUS1.iter().enumerate() {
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

#[inline]
fn fill_block(pixels: &mut [u32], w: i32, h: i32, x0: i32, y0: i32, sz: i32, color: u32) {
    for dy in 0..sz {
        let py = y0 + dy;
        if py < 0 || py >= h {
            continue;
        }
        let row_off = (py * w) as usize;
        for dx in 0..sz {
            let px = x0 + dx;
            if px >= 0 && px < w {
                pixels[row_off + px as usize] = color;
            }
        }
    }
}

/// Renders Mario, optional ? block, coin, and shadow into a transient 32-bit premultiplied ARGB DIB
/// and commits via `UpdateLayeredWindow`, freeing all pixel memory immediately.
pub fn render_pet_window(
    hwnd: HWND,
    pet: &MarioPet,
    geom: &PetGeometry,
    costume_idx: u8,
    ground_y: i32,
) {
    let costume: &Costume = &COSTUMES[(costume_idx as usize).min(COSTUMES.len() - 1)];
    let s = geom.scale;
    let w = geom.win_w;
    let h = geom.win_h;

    // Anchor window at ground_y during ground actions/local jumps so the ? block stays stationary.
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
        let mario_oy = base_mario_oy + local_jump_dy;

        // Ground shadow when resting or jumping near the taskbar.
        if !pet.dragging && win_y == ground_y {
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

        // Draw the coin before the ? block so it emerges from behind the top edge.
        let block_y_base = 17 * s;
        if pet.coin_ticks > 0 {
            let age = 26 - (pet.coin_ticks as i32).min(26);
            let coin_y = (block_y_base - 8 * s) - (age * s / 2);
            let frame = ((pet.frame_counter / 2) as usize) % COIN_FRAMES.len();
            draw_sprite_16x16(
                pixels,
                w,
                h,
                &COIN_FRAMES[frame],
                &COSTUMES[0].colors,
                sprite_ox,
                coin_y.max(s),
                s,
                false,
            );
            if age >= 5 && age <= 24 {
                draw_plus1(
                    pixels,
                    w,
                    h,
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
            draw_sprite_16x16(
                pixels,
                w,
                h,
                blk,
                &COSTUMES[0].colors,
                sprite_ox,
                block_y_base + bump,
                s,
                false,
            );
        }

        let sprite = match pet.action {
            PetAction::Walk => match (pet.frame_counter / 4) % 4 {
                0 => &MARIO_WALK_1,
                2 => &MARIO_WALK_2,
                _ => &MARIO_IDLE,
            },
            PetAction::Jump | PetAction::BlockRun | PetAction::Fall => &MARIO_JUMP,
            PetAction::Sit => &MARIO_SIT,
            PetAction::Sleep => &MARIO_SLEEP,
            PetAction::Wave => {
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
            PetAction::Idle => {
                if (pet.frame_counter % 24) == 22 {
                    &MARIO_BLINK
                } else {
                    &MARIO_IDLE
                }
            }
        };

        draw_sprite_16x16(
            pixels,
            w,
            h,
            sprite,
            &costume.colors,
            sprite_ox,
            mario_oy,
            s,
            !pet.facing_right,
        );

        if pet.action == PetAction::Sleep {
            let phase = (pet.frame_counter % 4) as i32;
            let zx = sprite_ox + 13 * s;
            let zy = mario_oy - 2 * s - phase * s;
            draw_z_bubble(pixels, w, h, zx, zy, (s / 2).max(1), 0xFFE2_E8F0);
            if phase >= 1 {
                draw_z_bubble(
                    pixels,
                    w,
                    h,
                    zx + 4 * s,
                    zy - 4 * s,
                    (s / 2).max(1),
                    0xFF94_A3B8,
                );
            }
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
