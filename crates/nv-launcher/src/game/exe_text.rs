//! Map setting addresses to file bytes and read text only when the setting name matches.

use super::{child, Game};

impl Game {
    /// The default text of the game setting `name` as the player's `FalloutNV.exe` 1.4.0.525
    /// holds it ([`SETTINGS`]: the addresses its static initializer pushes, `PUSH value; PUSH
    /// name; MOV ECX, setting; CALL 0040c150`). Read from the exe's `.rdata`, which the Steam
    /// exe keeps unpacked (only its code is encrypted; `engine_core::exe`). The name must stand
    /// at its address, else the exe is not 1.4.0.525 and None is the answer.
    pub fn exe_setting_text(&self, name: &str) -> Option<String> {
        let &(_, name_va, value_va) = SETTINGS.iter().find(|(n, _, _)| *n == name)?;
        let exe = std::fs::read(child(&self.folder, "FalloutNV.exe")?).ok()?;
        let pe = Pe::parse(&exe)?;
        let text_at = |va: u32| -> Option<String> {
            let off = pe.offset_of(va)?;
            let end = exe.get(off..)?.iter().position(|&b| b == 0)?;
            // The game's text is Windows-1252, one character a byte.
            Some(exe[off..off + end].iter().map(|&b| b as char).collect())
        };
        (text_at(name_va)? == name).then(|| text_at(value_va))?
    }
}

/// The terminal's game settings with text: name, the name's address and the default value's
/// address in FalloutNV.exe 1.4.0.525 (their static initializers 00f6daa0, 00f6dad0, 00f6dc80,
/// 00f6dc20 and 00f6df20 push them). FalloutNV.esm has no GMST for any of them.
const SETTINGS: [(&str, u32, u32); 5] = [
    ("sComputersHeader1", 0x0105_a540, 0x0105_a554),
    ("sComputersHeader2", 0x0105_a580, 0x0105_a594),
    ("sHackingIntro01", 0x0105_a6c8, 0x0105_a6d8),
    ("sComputersLogon", 0x0105_a680, 0x0105_a690),
    ("sHackingHeader2", 0x0105_a930, 0x0105_a940),
];

/// The sections of a 32-bit PE file: enough to turn addresses into file offsets.
struct Pe {
    base: u32,
    /// (virtual address, virtual size, file offset, file size) of each section.
    sections: Vec<(u32, u32, u32, u32)>,
}

impl Pe {
    fn parse(b: &[u8]) -> Option<Pe> {
        let u16_at = |o: usize| Some(u16::from_le_bytes(b.get(o..o + 2)?.try_into().ok()?));
        let u32_at = |o: usize| Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?));
        let pe = u32_at(0x3c)? as usize;
        if b.get(pe..pe + 4)? != b"PE\0\0" {
            return None;
        }
        let count = u16_at(pe + 6)? as usize;
        let optional = u16_at(pe + 20)? as usize;
        let base = u32_at(pe + 24 + 28)?;
        let table = pe + 24 + optional;
        let sections = (0..count)
            .map(|i| {
                let s = table + i * 40;
                Some((
                    u32_at(s + 12)?,
                    u32_at(s + 8)?,
                    u32_at(s + 20)?,
                    u32_at(s + 16)?,
                ))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Pe { base, sections })
    }

    fn offset_of(&self, address: u32) -> Option<usize> {
        let rva = address.checked_sub(self.base)?;
        self.sections.iter().find_map(|&(va, vsize, raw, size)| {
            (rva >= va && rva < va + vsize.max(size) && rva - va < size)
                .then(|| (raw + (rva - va)) as usize)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Game, Pe};

    #[test]
    fn only_raw_section_bytes_and_terminated_matching_settings_are_read() {
        let mut bytes = vec![0u8; 256];
        bytes[0x3c] = 64;
        bytes[64..68].copy_from_slice(b"PE\0\0");
        bytes[70] = 1;
        bytes[84] = 32;
        bytes[116..120].copy_from_slice(&0x0040_0000u32.to_le_bytes());
        bytes[128] = 8;
        bytes[132..136].copy_from_slice(&0x00c5_a540u32.to_le_bytes());
        bytes[136] = 4;
        bytes[140..144].copy_from_slice(&256u32.to_le_bytes());
        let pe = Pe::parse(&bytes).unwrap();
        assert_eq!(pe.offset_of(0x0105_a543), Some(259));
        assert_eq!(pe.offset_of(0x0105_a544), None);
        assert_eq!(pe.offset_of(0x003f_ffff), None);
        for end in [0, 63, 67, 119, 143] {
            assert!(Pe::parse(&bytes[..end]).is_none());
        }
        bytes[64] = 0;
        assert!(Pe::parse(&bytes).is_none());
        bytes[64] = b'P';
        bytes[128] = 22;
        bytes[136] = 22;
        bytes.extend_from_slice(b"sComputersHeader1\0\0\0\xe9\0");
        let folder = std::env::temp_dir().join(format!("mci-settings-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let game = Game {
            data: folder.join("Data"),
            folder,
        };
        let read = |b: &[u8]| {
            std::fs::write(game.folder.join("FalloutNV.exe"), b).unwrap();
            game.exe_setting_text("sComputersHeader1")
        };
        assert_eq!(read(&bytes).as_deref(), Some("é"));
        assert_eq!(read(&bytes[..277]), None);
        bytes[256] = b'X';
        assert_eq!(read(&bytes), None);
        std::fs::remove_dir_all(game.folder).unwrap();
    }
}
