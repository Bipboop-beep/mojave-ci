use engine_core::{Engine, Ret};
const FORM: u32 = 0x240;
const LENGTH: u32 = FORM + 4;
const FLAGS: u32 = FORM + 8;
pub(super) const TAG: u32 = 0x258;
pub(super) const SIZE: u32 = 0x25c;
pub(super) const OFFSET: u32 = 0x268;
const FILE: u32 = 0x10;
const SEEK: u32 = 0x14;
const SWAPPED: u32 = 0x299;
pub(super) const HEADER: u32 = 6;
const WORD: u32 = 4;
const HANDLE: u32 = 0x24;
const GOOD: u32 = 0x2c;
const LENGTH_READ: u32 = 0x14;
const POS: u32 = 0x18;
const BUFFER: u32 = 0x20;
const TRUE_POS: u32 = 0x150;
const OWNER: u32 = TRUE_POS + WORD;
#[allow(dead_code)]
pub const READ_DATA: u32 = 0x00b0_0650;
const FILE_OFFSET: u32 = 0x264;
const CHUNK_OFFSET: u32 = 0x26c;
const FORM_HEADER: u32 = 0x18;
const SEEK_MODE: u32 = 0x010a_2480;
const RECORD_TAG: u32 = 0x0118_7020;
const CACHE_VALUE: u32 = 0x011c_54f0;
const CACHE_KEY: u32 = 0x011c_54f4;
const TYPE_TAG: u32 = u32::from_le_bytes(*b"TEST");

pub fn record(e: &mut Engine, file: u32, kind: u32, tags: Vec<u32>, size: u32) {
    stream(
        e,
        file,
        kind,
        tags.into_iter().map(|tag| (tag, size)).collect(),
    );
}

pub(super) fn stream(e: &mut Engine, file: u32, kind: u32, chunks: Vec<(u32, u32)>) -> u32 {
    e.map(CACHE_VALUE, 2 * WORD);
    e.map(SEEK_MODE, WORD);
    e.map(RECORD_TAG, WORD);
    e.mem.set_u32(CACHE_VALUE, kind);
    e.mem.set_u32(CACHE_KEY, TYPE_TAG);
    e.mem.set_u32(file + FORM, TYPE_TAG);
    let len = chunks.iter().map(|(_, size)| size + HEADER).sum();
    e.mem.set_u32(file + LENGTH, len);
    for field in [FLAGS, OFFSET, TAG, SIZE, FILE_OFFSET, CHUNK_OFFSET] {
        e.mem.set_u32(file + field, 0);
    }

    let stream = e.mem.alloc(OWNER + WORD);
    let table = e.mem.alloc(SEEK + WORD);
    let buffer = e.mem.alloc(len.max(WORD));
    let mut offset = 0;
    let swapped = e.mem.u8(file + SWAPPED) != 0;
    for (tag, size) in chunks {
        let size = u16::try_from(size).unwrap();
        let start = buffer + offset;
        e.mem
            .set_u32(start, if swapped { tag.swap_bytes() } else { tag });
        e.mem
            .set_u16(start + WORD, if swapped { size.swap_bytes() } else { size });
        offset += HEADER + u32::from(size);
    }
    e.mem.set_u32(file + FILE, stream);
    e.mem.set_u32(stream + OWNER, file);
    e.mem.set_u32(stream, table);
    e.mem.set_u32(stream + HANDLE, stream);
    e.mem.set_u8(stream + GOOD, u8::from(len != 0));
    e.mem.set_u32(stream + LENGTH_READ, len);
    e.mem.set_u32(stream + BUFFER, buffer);
    e.mem.set_u32(table + SEEK, table);
    // The uncompressed file starts at the end of the form header.
    e.register_double(table, move |e, a| {
        let offset = a[1].checked_sub(FORM_HEADER).unwrap();
        assert_eq!(offset, e.mem.u32(file + OFFSET));
        e.mem.set_u32(stream + POS, offset);
        e.mem.set_u32(stream + TRUE_POS, a[1]);
        Ret::default()
    });
    buffer
}

#[allow(dead_code)]
pub fn read_data(e: &mut Engine, mut fill: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static) {
    e.register_double(READ_DATA, move |e, words| {
        let file = e.mem.u32(words[0] + OWNER);
        if e.mem.u32(file + TAG) == 0 {
            let stream = words[0];
            let position = e.mem.u32(stream + POS);
            let available = e.mem.u32(stream + LENGTH_READ).saturating_sub(position);
            let count = words[2].min(available);
            let source = e.mem.u32(stream + BUFFER) + position;
            for index in 0..count {
                e.mem.set_u8(words[1] + index, e.mem.u8(source + index));
            }
            e.mem.set_u32(stream + POS, position + count);
            return Ret {
                eax: count,
                ..Ret::default()
            };
        }
        fill(e, &[file, words[1], words[2]]);
        Ret {
            eax: words[2],
            ..Ret::default()
        }
    });
}
