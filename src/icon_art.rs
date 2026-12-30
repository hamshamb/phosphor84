// Shared by build.rs (for the .ico) and the game (for the window icon).

const ICON_ART: [&str; 16] = [
    ".kkkkkkkkkkkkkk.",
    "kssssssssssssssk",
    "kssssssssssssssk",
    "ksGGGgGGGgGGGgsk",
    "ksGggdGggdGggdsk",
    "ksGggdGggdGggdsk",
    "ksgdddgdddgdddsk",
    "ksssssGGGgsssssk",
    "ksssssGggdsssssk",
    "ksssssGggdsssssk",
    "ksssssgdddsssssk",
    "kssssssssssssssk",
    "ksaaassssssssssk",
    "kssssssssssssssk",
    "kkkkkkkkkkkkkkkk",
    ".kkkkkkkkkkkkkk.",
];

fn icon_color(c: u8) -> [u8; 4] {
    match c {
        b'k' => [0x1a, 0x1d, 0x22, 0xff],
        b's' => [0x06, 0x14, 0x0c, 0xff],
        b'G' => [0x9d, 0xff, 0xb0, 0xff],
        b'g' => [0x3e, 0xe8, 0x6a, 0xff],
        b'd' => [0x17, 0x8a, 0x3a, 0xff],
        b'a' => [0xff, 0xb0, 0x00, 0xff],
        _ => [0, 0, 0, 0],
    }
}

/// Row-major RGBA pixels of the icon at `size` x `size`, nearest-neighbour scaled.
pub fn icon_rgba(size: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        let row = ICON_ART[y * 16 / size].as_bytes();
        for x in 0..size {
            let c = *row.get(x * 16 / size).unwrap_or(&b'k');
            let mut px = icon_color(c);
            if size >= 32 && c == b's' && (y * 16 / size) % 2 == 1 {
                px = [0x04, 0x0e, 0x08, 0xff];
            }
            out.extend_from_slice(&px);
        }
    }
    out
}
