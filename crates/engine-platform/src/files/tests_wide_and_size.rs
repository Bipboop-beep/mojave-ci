use super::*;

fn wide(e: &mut Engine, text: &str) -> u32 {
    let units: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    let at = e.mem.alloc(2 * units.len() as u32);
    for (i, u) in units.iter().enumerate() {
        e.mem.set_u16(at + 2 * i as u32, *u);
    }
    at
}

#[test]
fn create_file_w_opens_as_create_file_a_and_the_size_follows_the_writes() {
    let mut e = Engine::new();
    let name = wide(&mut e, "C:\\Some\\Measured.bin");
    let h = create_file_w(
        &mut e,
        Ptr::new(name),
        GENERIC_WRITE | GENERIC_READ,
        0,
        0,
        CREATE_ALWAYS,
        0x80,
        0,
    );
    assert_ne!(h, INVALID_HANDLE_VALUE);
    assert_eq!(e.kernel.last_error, ERROR_SUCCESS);
    let data = e.mem.alloc(0x10);
    assert_eq!(
        write_file(&mut e, h, Ptr::new(data), 0x0b, Ptr::new(0), 0),
        1
    );
    let size = e.mem.alloc(8);
    e.mem.set_u32(size, 0x5555_5555);
    e.mem.set_u32(size + 4, 0x5555_5555);
    e.kernel.last_error = 0x1234;
    assert_eq!(get_file_size_ex(&mut e, h, Ptr::new(size)), 1);
    assert_eq!((e.mem.u32(size), e.mem.u32(size + 4)), (0x0b, 0));
    assert_eq!(e.kernel.last_error, 0x1234);
    assert!(state!(e)
        .disk
        .files
        .contains_key(b"c:\\some\\measured.bin".as_slice()));
    // CREATE_NEW on it now fails as CreateFileA does.
    let again = create_file_w(
        &mut e,
        Ptr::new(name),
        GENERIC_READ,
        0,
        0,
        CREATE_NEW,
        0x80,
        0,
    );
    assert_eq!(again, INVALID_HANDLE_VALUE);
    assert_eq!(e.kernel.last_error, ERROR_FILE_EXISTS);
}

#[test]
fn get_file_size_ex_on_a_handle_that_is_not_open_fails_and_keeps_the_size() {
    let mut e = Engine::new();
    let size = e.mem.alloc(8);
    e.mem.set_u32(size, 0x5555_5555);
    for handle in [0u32, 0xffff_ffff, 0x1230] {
        e.kernel.last_error = 0;
        assert_eq!(get_file_size_ex(&mut e, handle, Ptr::new(size)), 0);
        assert_eq!(e.kernel.last_error, ERROR_INVALID_HANDLE);
        assert_eq!(e.mem.u32(size), 0x5555_5555);
    }
}
