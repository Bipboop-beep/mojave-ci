//! One read or write through an `NiStream`'s binary stream, as the compiler put it into the
//! `LoadBinary` and `SaveBinary` functions: the component size goes through a stack word of the
//! caller, and the stream's position moves on by the bytes its function answers.

use engine_core::{args, Engine};

/// `NiStream`'s input stream (+0x24c) and output stream (+0x250).
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
/// A binary stream's position (+4), read function (+8) and write function (+0xc).
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
const BINARY_STREAM_WRITE: u32 = 0xc;

/// Reads `size` bytes into `buffer` as components of `component` bytes, through the word at `slot`.
pub(crate) fn stream_read(
    e: &mut Engine,
    stream: u32,
    buffer: u32,
    size: u32,
    component: u32,
    slot: u32,
) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
    e.mem.set_u32(slot, component);
    let bytes = e.call(read, &args![input, buffer, size, slot, 1u32]).u32();
    let position = e.mem.u32(input.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

/// Writes `size` bytes from `buffer` as components of `component` bytes, through the word at `slot`.
pub(crate) fn stream_write(
    e: &mut Engine,
    stream: u32,
    buffer: u32,
    size: u32,
    component: u32,
    slot: u32,
) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(BINARY_STREAM_WRITE));
    e.mem.set_u32(slot, component);
    let bytes = e
        .call(write, &args![output, buffer, size, slot, 1u32])
        .u32();
    let position = e.mem.u32(output.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        output.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

/// Reads `size` bytes into `destination` as one component, through the word at `count`.
pub(crate) fn read_bytes(e: &mut Engine, stream: u32, destination: u32, size: u32, count: u32) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
    e.mem.set_u32(count, size);
    let done = e
        .call(read, &args![input, destination, size, count, 1u32])
        .u32();
    let position = e.mem.u32(input.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(done),
    );
}

/// Writes `size` bytes from `source` as one component, through the word at `count`.
pub(crate) fn write_bytes(e: &mut Engine, stream: u32, source: u32, size: u32, count: u32) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(BINARY_STREAM_WRITE));
    e.mem.set_u32(count, size);
    let done = e
        .call(write, &args![output, source, size, count, 1u32])
        .u32();
    let position = e.mem.u32(output.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        output.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(done),
    );
}

/// Reads 4 bytes into `destination` as one component, through the word at `count`.
pub(crate) fn read_word(e: &mut Engine, stream: u32, destination: u32, count: u32) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let function = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
    e.mem.set_u32(count, 4);
    let done = e
        .call(function, &args![input, destination, 4u32, count, 1u32])
        .u32();
    let position = e.mem.u32(input.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(done),
    );
}

/// Moves `size` bytes as one component through the binary stream at `stream + side` with its function
/// at `function`, through the word at `slot`.
pub(crate) fn stream_transfer(
    e: &mut Engine,
    stream: u32,
    side: u32,
    function: u32,
    buffer: u32,
    size: u32,
    slot: u32,
) {
    let binary = e.mem.u32(stream.wrapping_add(side));
    let transfer = e.mem.u32(binary.wrapping_add(function));
    e.mem.set_u32(slot, size);
    let bytes = e
        .call(transfer, &args![binary, buffer, size, slot, 1u32])
        .u32();
    let position = e.mem.u32(binary.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        binary.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

/// Moves 4 bytes as one component through the binary stream at `stream + slot` with its function at
/// `function`, through the word at `component_size`.
pub(crate) fn transfer_word(
    e: &mut Engine,
    stream: u32,
    slot: u32,
    function: u32,
    buffer: u32,
    component_size: u32,
) {
    let binary = e.mem.u32(stream.wrapping_add(slot));
    let transfer = e.mem.u32(binary.wrapping_add(function));
    e.mem.set_u32(component_size, 4);
    let bytes = e
        .call(transfer, &args![binary, buffer, 4u32, component_size, 1u32])
        .u32();
    let position = e.mem.u32(binary.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        binary.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}
