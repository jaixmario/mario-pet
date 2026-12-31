const MARIO_ICON_ROWS: [&str; 16] = [
    "....RRRRRR......",
    "...RRRRWWRR.....",
    "..RRRRRRRRRRR...",
    "..DDDSSSSS......",
    ".DSDSSSSSDSS....",
    ".DSDDSSSSSDSSS..",
    ".DDSSSSSDDDD....",
    "...SSSSSSSS.....",
    "..RRRBRRR.......",
    ".RRRRBRRBRRR....",
    "WRRBBBBBBBRRW...",
    "WW.BBGBBGBB.WW..",
    "...BBBBBBBB.....",
    "...BBB..BBB.....",
    "..DDD....DDD....",
    ".DDDD....DDDD...",
];

fn pixel_bgra(ch: u8) -> [u8; 4] {
    match ch {
        b'R' => [0x21, 0x25, 0xE5, 0xFF], // Crimson
        b'S' => [0x9C, 0xD0, 0xFB, 0xFF], // Skin
        b'B' => [0xEB, 0x63, 0x25, 0xFF], // Blue overalls
        b'D' => [0x1A, 0x16, 0x1E, 0xFF], // Dark outline/boots/eyes
        b'G' => [0x15, 0xCC, 0xFA, 0xFF], // Gold buttons
        b'W' => [0xFC, 0xFA, 0xF8, 0xFF], // White gloves/emblem
        _ => [0x00, 0x00, 0x00, 0x00],
    }
}

fn build_icon_dib(size: usize) -> Vec<u8> {
    let xor_bytes = size * size * 4;
    let mask_stride = ((size + 31) / 32) * 4;
    let mask_bytes = mask_stride * size;
    let mut out = Vec::with_capacity(40 + xor_bytes + mask_bytes);

    // BITMAPINFOHEADER (biHeight = 2 * size for XOR + AND mask)
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(size as i32).to_le_bytes());
    out.extend_from_slice(&((size * 2) as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    out.extend_from_slice(&((xor_bytes + mask_bytes) as u32).to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);

    // Bottom-up BGRA XOR bitmap (nearest-neighbor upscaled from 16x16)
    for py in (0..size).rev() {
        let sy = (py * 16) / size;
        let row = MARIO_ICON_ROWS[sy].as_bytes();
        for px in 0..size {
            let sx = (px * 16) / size;
            out.extend_from_slice(&pixel_bgra(row[sx]));
        }
    }

    // Bottom-up 1-bit AND mask (1 = transparent, 0 = opaque)
    for py in (0..size).rev() {
        let sy = (py * 16) / size;
        let row = MARIO_ICON_ROWS[sy].as_bytes();
        let mut mask_row = vec![0u8; mask_stride];
        for px in 0..size {
            let sx = (px * 16) / size;
            if row[sx] == b'.' {
                mask_row[px / 8] |= 0x80 >> (px % 8);
            }
        }
        out.extend_from_slice(&mask_row);
    }

    out
}

fn push_res_entry(buf: &mut Vec<u8>, res_type: u16, res_id: u16, data: &[u8]) {
    buf.extend_from_slice(&(data.len() as u32).to_le_bytes()); // DataSize
    buf.extend_from_slice(&32u32.to_le_bytes()); // HeaderSize
    buf.extend_from_slice(&0xFFFFu16.to_le_bytes());
    buf.extend_from_slice(&res_type.to_le_bytes());
    buf.extend_from_slice(&0xFFFFu16.to_le_bytes());
    buf.extend_from_slice(&res_id.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes()); // DataVersion
    buf.extend_from_slice(&0x1010u16.to_le_bytes()); // MemoryFlags (MOVEABLE | PURE)
    buf.extend_from_slice(&0x0409u16.to_le_bytes()); // LanguageId (en-US)
    buf.extend_from_slice(&0u32.to_le_bytes()); // Version
    buf.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
    buf.extend_from_slice(data);
    while buf.len() % 4 != 0 {
        buf.push(0);
    }
}

pub fn write_mario_icon_res(out_path: &Path) {
    write_mario_res_with_manifest(out_path, None);
}

#[allow(dead_code)]
pub fn write_mario_res_with_manifest(out_path: &Path, manifest_path: Option<&Path>) {
    const SIZES: [usize; 5] = [16, 32, 48, 64, 128];
    let mut res = Vec::with_capacity(64 * 1024);

    // Required 32-byte dummy header at start of every Win32 .res file
    res.extend_from_slice(&0u32.to_le_bytes());
    res.extend_from_slice(&32u32.to_le_bytes());
    res.extend_from_slice(&0xFFFFu16.to_le_bytes());
    res.extend_from_slice(&0u16.to_le_bytes());
    res.extend_from_slice(&0xFFFFu16.to_le_bytes());
    res.extend_from_slice(&0u16.to_le_bytes());
    res.extend_from_slice(&[0u8; 16]);

    let mut group = Vec::with_capacity(6 + SIZES.len() * 14);
    group.extend_from_slice(&0u16.to_le_bytes()); // idReserved
    group.extend_from_slice(&1u16.to_le_bytes()); // idType = 1 (Icon)
    group.extend_from_slice(&(SIZES.len() as u16).to_le_bytes()); // idCount

    for (idx, &sz) in SIZES.iter().enumerate() {
        let icon_id = (idx + 1) as u16;
        let dib = build_icon_dib(sz);
        push_res_entry(&mut res, 3, icon_id, &dib); // RT_ICON = 3

        group.push(sz as u8); // bWidth
        group.push(sz as u8); // bHeight
        group.push(0); // bColorCount
        group.push(0); // bReserved
        group.extend_from_slice(&1u16.to_le_bytes()); // wPlanes
        group.extend_from_slice(&32u16.to_le_bytes()); // wBitCount
        group.extend_from_slice(&(dib.len() as u32).to_le_bytes()); // dwBytesInRes
        group.extend_from_slice(&icon_id.to_le_bytes()); // nID
    }

    push_res_entry(&mut res, 14, 1, &group); // RT_GROUP_ICON = 14, ID = 1

    if let Some(mpath) = manifest_path {
        let manifest = std::fs::read(mpath).expect("failed to read app.manifest");
        push_res_entry(&mut res, 24, 1, &manifest); // RT_MANIFEST = 24, ID = 1
    }

    std::fs::write(out_path, &res).expect("failed to write mario_icon.res");
}
