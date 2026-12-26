//! Walk plugin groups and select valid sound records by editor ID.

use std::io::{Read, Seek, SeekFrom};

/// What a SOUN record says of its sound: the file or folder (`FNAM`, under `Data\Sound`), its
/// flags and its static attenuation (hundredths of a decibel; `SNDD`, or `SNDX` in older
/// records: both hold the flags at 4 and the static attenuation at 8).
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub file: String,
    pub flags: u32,
    pub attenuation: u16,
}

/// The largest SOUN record read (FalloutNV.esm's are a few hundred bytes).
pub const MOST_RECORD: u32 = 64 * 1024;

/// The record's sound loops (its flag 0x10, `005e39b0`).
pub const LOOP: u32 = 0x10;

/// The SOUN records named `wanted` (editor ids, any case) in the plugin `file`, walked group by
/// group: every other top group is skipped by its size. A compressed record is passed over (no
/// SOUN record of FalloutNV.esm is).
pub fn soun_records<R: Read + Seek>(
    file: &mut R,
    wanted: &[&str],
) -> std::io::Result<Vec<(String, Record)>> {
    let mut found = Vec::new();
    let head = header(file)?;
    // The file's own header record (TES4).
    file.seek(SeekFrom::Current(i64::from(head.1)))?;
    while let Ok((kind, size, label, _)) = header(file) {
        if &kind != b"GRUP" {
            break;
        }
        let body = u64::from(size).saturating_sub(24);
        if &label != b"SOUN" {
            file.seek(SeekFrom::Current(body as i64))?;
            continue;
        }
        let mut left = body;
        while left >= 24 {
            let (kind, size, _, flags) = header(file)?;
            left -= 24;
            // A record larger than what is left of the group, or than any SOUN record could be,
            // is a damaged file: nothing more is read from it (no allocation of its size).
            if u64::from(size) > left || size > MOST_RECORD {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("a record of {size} bytes in a SOUN group of {left} left"),
                ));
            }
            let mut data = vec![0u8; size as usize];
            file.read_exact(&mut data)?;
            left = left.saturating_sub(u64::from(size));
            if &kind != b"SOUN" || flags & 0x0004_0000 != 0 {
                continue;
            }
            if let Some((id, r)) = record(&data) {
                if wanted.iter().any(|w| w.eq_ignore_ascii_case(&id)) {
                    found.push((id, r));
                }
            }
        }
        break;
    }
    Ok(found)
}

/// A record or group header: its type, size, the group's label (or the record's flags' bytes)
/// and the record's flags.
fn header<R: Read>(file: &mut R) -> std::io::Result<([u8; 4], u32, [u8; 4], u32)> {
    let mut h = [0u8; 24];
    file.read_exact(&mut h)?;
    let u = |o: usize| u32::from_le_bytes([h[o], h[o + 1], h[o + 2], h[o + 3]]);
    Ok((
        [h[0], h[1], h[2], h[3]],
        u(4),
        [h[8], h[9], h[10], h[11]],
        u(8),
    ))
}

/// A SOUN record's editor id and sound, from its subrecords.
fn record(data: &[u8]) -> Option<(String, Record)> {
    let (mut id, mut file, mut sound) = (None, None, None);
    let mut at = 0;
    while at + 6 <= data.len() {
        let kind = &data[at..at + 4];
        let n = usize::from(u16::from_le_bytes([data[at + 4], data[at + 5]]));
        let body = data.get(at + 6..at + 6 + n)?;
        let text = || {
            body.iter()
                .take_while(|&&b| b != 0)
                .map(|&b| b as char)
                .collect::<String>()
        };
        match kind {
            b"EDID" => id = Some(text()),
            b"FNAM" => file = Some(text()),
            b"SNDD" | b"SNDX" if n >= 10 => {
                sound = Some((
                    u32::from_le_bytes([body[4], body[5], body[6], body[7]]),
                    u16::from_le_bytes([body[8], body[9]]),
                ))
            }
            _ => {}
        }
        at += 6 + n;
    }
    let (flags, attenuation) = sound.unwrap_or((0, 0));
    Some((
        id?,
        Record {
            file: file?,
            flags,
            attenuation,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::{soun_records, Record, LOOP, MOST_RECORD};

    /// A record or group: its header (type, size, label or flags) and body.
    fn unit(kind: &[u8; 4], label: [u8; 4], body: &[u8], group: bool) -> Vec<u8> {
        let mut v = kind.to_vec();
        let size = if group { body.len() + 24 } else { body.len() };
        v.extend((size as u32).to_le_bytes());
        v.extend(label);
        v.extend([0u8; 12]);
        v.extend(body);
        v
    }

    fn sub(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut v = kind.to_vec();
        v.extend((body.len() as u16).to_le_bytes());
        v.extend(body);
        v
    }

    /// A SOUN record of made-up values: editor id, file, flags, static attenuation, in `SNDD`
    /// (36 bytes) or the older `SNDX` (12).
    fn soun(id: &str, file: &str, flags: u32, att: u16, old: bool) -> Vec<u8> {
        let mut d = vec![0u8; if old { 12 } else { 36 }];
        d[4..8].copy_from_slice(&flags.to_le_bytes());
        d[8..10].copy_from_slice(&att.to_le_bytes());
        let mut body = sub(b"EDID", format!("{id}\0").as_bytes());
        body.extend(sub(b"FNAM", format!("{file}\0").as_bytes()));
        body.extend(sub(if old { b"SNDX" } else { b"SNDD" }, &d));
        unit(b"SOUN", [0; 4], &body, false)
    }

    /// Only the SOUN group is read, every other group passed by its size; the records named are
    /// found by editor id (any case), from SNDD or SNDX; a compressed one is passed over.
    #[test]
    fn the_soun_records_are_read_by_editor_id() {
        let mut esm = unit(b"TES4", [0; 4], &sub(b"HEDR", &[0; 12]), false);
        // A group of something else, holding a SOUN-looking record that must not be read.
        let decoy = soun("UIMenuOK", "wrong.wav", 0, 1, false);
        esm.extend(unit(b"GRUP", *b"WEAP", &decoy, true));
        let mut group = soun("UIMenuOK", "fx\\made\\ok.wav", 0, 308, false);
        group.extend(soun("SomethingElse", "x.wav", 0, 5, false));
        group.extend(soun(
            "UIHackingCharEnter",
            "fx\\made\\enter\\",
            0x10,
            485,
            true,
        ));
        let mut packed = soun("UIMenuFocus", "f.wav", 0, 1, false);
        packed[8..12].copy_from_slice(&0x0004_0000u32.to_le_bytes());
        group.extend(packed);
        esm.extend(unit(b"GRUP", *b"SOUN", &group, true));
        esm.extend(unit(b"GRUP", *b"MGEF", &[1, 2, 3], true));
        let mut r = std::io::Cursor::new(esm);
        let found =
            soun_records(&mut r, &["uimenuok", "UIHackingCharEnter", "UIMenuFocus"]).unwrap();
        assert_eq!(
            found,
            [
                (
                    "UIMenuOK".to_string(),
                    Record {
                        file: "fx\\made\\ok.wav".into(),
                        flags: 0,
                        attenuation: 308,
                    }
                ),
                (
                    "UIHackingCharEnter".to_string(),
                    Record {
                        file: "fx\\made\\enter\\".into(),
                        flags: LOOP,
                        attenuation: 485,
                    }
                ),
            ]
        );
        // A file that is no plugin: nothing, no panic.
        assert!(soun_records(&mut std::io::Cursor::new(vec![1u8; 10]), &["x"]).is_err());
    }

    /// A damaged plugin whose SOUN record claims more bytes than its group holds, or more than
    /// any SOUN record could be: refused before anything of that size is made, no panic.
    #[test]
    fn an_oversized_record_is_refused_before_it_is_read() {
        let head = unit(b"TES4", [0; 4], &sub(b"HEDR", &[0; 12]), false);
        let mut huge = unit(b"SOUN", [0; 4], &[0; 8], false);
        huge[4..8].copy_from_slice(&0x7fff_fff0u32.to_le_bytes());
        let mut esm = head.clone();
        esm.extend(unit(b"GRUP", *b"SOUN", &huge, true));
        assert!(soun_records(&mut std::io::Cursor::new(esm), &["x"]).is_err());
        // Inside its group, but larger than a SOUN record can be.
        let big = unit(b"SOUN", [0; 4], &vec![0; MOST_RECORD as usize + 1], false);
        let mut esm = head;
        esm.extend(unit(b"GRUP", *b"SOUN", &big, true));
        assert!(soun_records(&mut std::io::Cursor::new(esm), &["x"]).is_err());
    }

    #[test]
    fn a_full_sound_record_fits_but_a_record_outside_the_group_does_not() {
        let read = |group: &[u8]| {
            let mut bytes = unit(b"TES4", [0; 4], &[], false);
            bytes.extend(unit(b"GRUP", *b"SOUN", group, true));
            soun_records(&mut std::io::Cursor::new(bytes), &["Test"])
        };
        let mut body = sub(b"EDID", b"Test\0");
        body.extend(sub(b"FNAM", b"file.wav\0"));
        body.extend(sub(b"JUNK", &vec![0; 65536 - body.len() - 6]));
        assert_eq!(body.len(), 65536);
        let valid = unit(b"SOUN", [0; 4], &body, false);
        let expected = [(
            "Test".to_string(),
            Record {
                file: "file.wav".into(),
                flags: 0,
                attenuation: 0,
            },
        )];
        assert_eq!(read(&valid).unwrap(), expected);
        let mut short = unit(b"SOUN", [0; 4], &[0], false);
        short[4] = 2;
        assert_eq!(
            read(&short).unwrap_err().kind(),
            std::io::ErrorKind::InvalidData
        );
        let mut bad = unit(b"SOUN", [0; 4], b"EDID\x04\x00a", false);
        bad.extend(valid);
        assert_eq!(read(&bad).unwrap(), expected);
    }
}
