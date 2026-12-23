//! Native rewrites of the `std::vector` storage, allocator, and checked-iterator template
//! instantiations from `unplaced-a-007` (`0065cfb0`–`0065e170`).
//!
//! Element sizes covered here: 8, 0x0c, 0x10, 0x1c, 0x20, 0x2c, 0x34, 0x38, and 0x58 bytes,
//! plus container proxy construction/destruction and checked-iterator construction, increment,
//! and inequality. Every function here is integer/pointer only (no floating-point math).

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{entry, typed_call, AbiFn, Engine};

const VECTOR_ALLOCATOR: u32 = 0x08;
const VECTOR_FIRST: u32 = 0x0c;
const VECTOR_LAST: u32 = 0x10;
const VECTOR_END: u32 = 0x14;

/// How `_Tidy` computes the element count passed to deallocation: signed `IDIV` or signed `SAR`.
#[derive(Clone, Copy)]
enum ElementStride {
    Divide(i32),
    Shift(u32),
}

impl ElementStride {
    fn count(self, bytes: u32) -> u32 {
        match self {
            Self::Divide(size) => (bytes as i32).wrapping_div(size) as u32,
            Self::Shift(shift) => ((bytes as i32) >> shift) as u32,
        }
    }
}

/// Shared body for `std::vector::_Buy(count)`: zeros `_Myfirst`, `_Mylast`, `_Myend`, returns
/// `false` for zero count, reports length error when `max_size() < count`, otherwise allocates
/// storage and sets all three pointers before returning `true`.
fn vector_buy(
    e: &mut Engine,
    this: Ptr,
    count: u32,
    get_max_size: fn(&mut Engine, Ptr) -> u32,
    alloc_fn: fn(&mut Engine, Ptr, u32) -> u32,
    element: u32,
) -> bool {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(VECTOR_FIRST), 0);
    e.mem.set_u32(base.wrapping_add(VECTOR_LAST), 0);
    e.mem.set_u32(base.wrapping_add(VECTOR_END), 0);
    if count == 0 {
        return false;
    }
    if get_max_size(e, this) < count {
        typed_call!(super::FAMILY, 0x0065_f640, super::vectors::length_error(e));
    } else {
        let allocator = Ptr::new(base.wrapping_add(VECTOR_ALLOCATOR));
        let block = alloc_fn(e, allocator, count);
        e.mem.set_u32(base.wrapping_add(VECTOR_FIRST), block);
        let first = e.mem.u32(base.wrapping_add(VECTOR_FIRST));
        e.mem.set_u32(base.wrapping_add(VECTOR_LAST), first);
        let first = e.mem.u32(base.wrapping_add(VECTOR_FIRST));
        let end = count.wrapping_mul(element).wrapping_add(first);
        e.mem.set_u32(base.wrapping_add(VECTOR_END), end);
    }
    true
}

/// Shared body for `std::vector::_Tidy()`: destroys live elements and deallocates storage when
/// `_Myfirst` is non-null, then clears `_Myfirst`, `_Mylast`, and `_Myend`.
fn vector_tidy(
    e: &mut Engine,
    this: Ptr,
    destroy_fn: fn(&mut Engine, Ptr, u32, u32),
    stride: ElementStride,
) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(VECTOR_FIRST)) != 0 {
        let last = e.mem.u32(base.wrapping_add(VECTOR_LAST));
        let first = e.mem.u32(base.wrapping_add(VECTOR_FIRST));
        destroy_fn(e, this, first, last);
        let bytes = e
            .mem
            .u32(base.wrapping_add(VECTOR_END))
            .wrapping_sub(e.mem.u32(base.wrapping_add(VECTOR_FIRST)));
        let count = stride.count(bytes);
        let first = e.mem.u32(base.wrapping_add(VECTOR_FIRST));
        let allocator = Ptr::new(base.wrapping_add(VECTOR_ALLOCATOR));
        typed_call!(
            super::FAMILY,
            0x0064_df10,
            super::colours::deallocate(e, allocator, first, count)
        );
    }
    e.mem.set_u32(base.wrapping_add(VECTOR_FIRST), 0);
    e.mem.set_u32(base.wrapping_add(VECTOR_LAST), 0);
    e.mem.set_u32(base.wrapping_add(VECTOR_END), 0);
}

// Typed from 0065cfb0
/// Forwards container proxy teardown to `0065d6e0`.
pub fn destroy_vector_base(e: &mut Engine, this: Ptr) {
    typed_call!(super::FAMILY, 0x0065_d6e0, destroy_container_proxy(e, this));
}

// Typed from 0065cfd0
/// Allocates storage for `count` 0x0c-byte vector elements (`_Buy`).
pub fn buy_0c(e: &mut Engine, this: Ptr, count: u32) -> bool {
    vector_buy(
        e,
        this,
        count,
        |e, v| typed_call!(super::FAMILY, 0x0065_db90, max_size_0c(e, v)),
        |e, a, n| typed_call!(super::FAMILY, 0x0065_dbb0, allocate_0c(e, a, n)),
        0x0c,
    )
}

// Typed from 0065d050
/// Destroys and releases storage of a 0x0c-byte element vector (`_Tidy`).
pub fn tidy_0c(e: &mut Engine, this: Ptr) {
    vector_tidy(
        e,
        this,
        |e, v, first, last| typed_call!(super::FAMILY, 0x0065_db60, destroy_0c(e, v, first, last)),
        ElementStride::Divide(0x0c),
    );
}

// Typed from 0065d0d0
/// Allocates storage for `count` 0x10-byte vector elements (`_Buy`).
pub fn buy_10(e: &mut Engine, this: Ptr, count: u32) -> bool {
    vector_buy(
        e,
        this,
        count,
        |e, v| typed_call!(super::FAMILY, 0x0064_de90, super::colours::max_size(e, v)),
        |e, a, n| {
            typed_call!(
                super::FAMILY,
                0x0064_df30,
                super::colours::allocate(e, a, n)
            )
        },
        0x10,
    )
}

// Typed from 0065d150
/// Destroys and releases storage of a 0x10-byte element vector (`_Tidy`).
pub fn tidy_10(e: &mut Engine, this: Ptr) {
    vector_tidy(
        e,
        this,
        |e, v, first, last| {
            typed_call!(
                super::FAMILY,
                0x0064_dee0,
                super::colours::destroy(e, v, first, last)
            );
        },
        ElementStride::Shift(4),
    );
}

// Typed from 0065d1c0
/// Allocates storage for `count` 8-byte vector elements (`_Buy`).
pub fn buy_08(e: &mut Engine, this: Ptr, count: u32) -> bool {
    vector_buy(
        e,
        this,
        count,
        |e, v| typed_call!(super::FAMILY, 0x0065_dbd0, max_size_08(e, v)),
        |e, a, n| typed_call!(super::FAMILY, 0x0065_dc20, allocate_08(e, a, n)),
        8,
    )
}

// Typed from 0065d240
/// Destroys and releases storage of an 8-byte element vector (`_Tidy`).
pub fn tidy_08(e: &mut Engine, this: Ptr) {
    vector_tidy(
        e,
        this,
        |e, v, first, last| typed_call!(super::FAMILY, 0x0065_dbf0, destroy_08(e, v, first, last)),
        ElementStride::Shift(3),
    );
}

// Typed from 0065d2b0
/// Allocates storage for `count` 0x20-byte vector elements (`_Buy`).
pub fn buy_20(e: &mut Engine, this: Ptr, count: u32) -> bool {
    vector_buy(
        e,
        this,
        count,
        |e, v| typed_call!(super::FAMILY, 0x0065_dc40, max_size_20(e, v)),
        |e, a, n| typed_call!(super::FAMILY, 0x0065_dd50, allocate_20(e, a, n)),
        0x20,
    )
}

// Typed from 0065d330
/// Destroys and releases storage of a 0x20-byte element vector (`_Tidy`).
pub fn tidy_20(e: &mut Engine, this: Ptr) {
    vector_tidy(
        e,
        this,
        |e, v, first, last| typed_call!(super::FAMILY, 0x0065_dc60, destroy_20(e, v, first, last)),
        ElementStride::Shift(5),
    );
}

// Typed from 0065d3a0
/// Constructs a vector's allocator base and container proxy from a by-value allocator word.
pub fn construct_vector_base(e: &mut Engine, this: Ptr, allocator: u32) -> Ptr {
    e.with_stack(8, |e, frame| {
        let arg_slot = frame.addr();
        let pushed = frame.addr() + 4;
        e.mem.set_u32(arg_slot, allocator);
        e.mem.set_u32(pushed, this.addr());
        typed_call!(
            super::FAMILY,
            0x0065_de30,
            allocator_copy_construct(e, Ptr::new(pushed), arg_slot)
        );
        let word = e.mem.u32(pushed);
        typed_call!(
            super::FAMILY,
            0x0065_dc90,
            construct_container_proxy(e, this, word)
        );
        typed_call!(
            super::FAMILY,
            0x0065_de30,
            allocator_copy_construct(e, this.byte_add(VECTOR_ALLOCATOR), arg_slot)
        );
    });
    this
}

// Typed from 0065d3e0
/// Allocates storage for `count` 0x2c-byte vector elements (`_Buy`).
pub fn buy_2c(e: &mut Engine, this: Ptr, count: u32) -> bool {
    vector_buy(
        e,
        this,
        count,
        |e, v| typed_call!(super::FAMILY, 0x0065_dd70, max_size_2c(e, v)),
        |e, a, n| typed_call!(super::FAMILY, 0x0065_ddc0, allocate_2c(e, a, n)),
        0x2c,
    )
}

// Typed from 0065d460
/// Destroys and releases storage of a 0x2c-byte element vector (`_Tidy`).
pub fn tidy_2c(e: &mut Engine, this: Ptr) {
    vector_tidy(
        e,
        this,
        |e, v, first, last| typed_call!(super::FAMILY, 0x0065_dd90, destroy_2c(e, v, first, last)),
        ElementStride::Divide(0x2c),
    );
}

// Typed from 0065d4e0
/// Allocates storage for `count` 0x34-byte vector elements (`_Buy`).
pub fn buy_34(e: &mut Engine, this: Ptr, count: u32) -> bool {
    vector_buy(
        e,
        this,
        count,
        |e, v| typed_call!(super::FAMILY, 0x0065_dde0, max_size_34(e, v)),
        |e, a, n| typed_call!(super::FAMILY, 0x0065_de40, allocate_34(e, a, n)),
        0x34,
    )
}

// Typed from 0065d560
/// Destroys and releases storage of a 0x34-byte element vector (`_Tidy`).
pub fn tidy_34(e: &mut Engine, this: Ptr) {
    vector_tidy(
        e,
        this,
        |e, v, first, last| typed_call!(super::FAMILY, 0x0065_de00, destroy_34(e, v, first, last)),
        ElementStride::Divide(0x34),
    );
}

// Typed from 0065d5e0
/// Allocates storage for `count` 0x38-byte vector elements (`_Buy`).
pub fn buy_38(e: &mut Engine, this: Ptr, count: u32) -> bool {
    vector_buy(
        e,
        this,
        count,
        |e, v| typed_call!(super::FAMILY, 0x0065_de60, max_size_38(e, v)),
        |e, a, n| typed_call!(super::FAMILY, 0x0065_deb0, allocate_38(e, a, n)),
        0x38,
    )
}

// Typed from 0065d660
/// Destroys and releases storage of a 0x38-byte element vector (`_Tidy`).
pub fn tidy_38(e: &mut Engine, this: Ptr) {
    vector_tidy(
        e,
        this,
        |e, v, first, last| typed_call!(super::FAMILY, 0x0065_de80, destroy_38(e, v, first, last)),
        ElementStride::Divide(0x38),
    );
}

// Typed from 0065d6e0
/// Releases the container proxy block at `+0` through its allocator at `+4`, then runs the empty
/// base destructor (`00483710`).
pub fn destroy_container_proxy(e: &mut Engine, this: Ptr) {
    let block = e.mem.u32(this.addr());
    typed_call!(
        super::FAMILY,
        0x0064_df10,
        super::colours::deallocate(e, this.byte_add(4), block, 1u32)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 0065d740
/// Erases `[first, last)` from a 0x1c-byte element vector and writes the resulting iterator.
pub fn erase_1c(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    first_base: u32,
    first: u32,
    last_base: u32,
    last: u32,
) -> Ptr {
    super::vectors::erase_with(
        e,
        this,
        result,
        [first_base, first],
        [last_base, last],
        |e, from, to, dest| {
            typed_call!(
                super::FAMILY,
                0x0065_e1f0,
                super::unplaced_a_008::copy_1c_checked(e, from, to, dest)
            )
        },
        |e, v, from, to| typed_call!(super::FAMILY, 0x0065_df10, destroy_1c(e, v, from, to)),
    )
}

// Typed from 0065d7e0
/// Allocates storage for `count` 0x1c-byte vector elements (`_Buy`).
pub fn buy_1c(e: &mut Engine, this: Ptr, count: u32) -> bool {
    vector_buy(
        e,
        this,
        count,
        |e, v| typed_call!(super::FAMILY, 0x0065_def0, max_size_1c(e, v)),
        |e, a, n| typed_call!(super::FAMILY, 0x0065_df40, allocate_1c(e, a, n)),
        0x1c,
    )
}

// Typed from 0065d860
/// Destroys and releases storage of a 0x1c-byte element vector (`_Tidy`).
pub fn tidy_1c(e: &mut Engine, this: Ptr) {
    vector_tidy(
        e,
        this,
        |e, v, first, last| typed_call!(super::FAMILY, 0x0065_df10, destroy_1c(e, v, first, last)),
        ElementStride::Divide(0x1c),
    );
}

// Typed from 0065d8e0
/// Erases `[first, last)` from a 0x58-byte element vector and writes the resulting iterator.
pub fn erase_58(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    first_base: u32,
    first: u32,
    last_base: u32,
    last: u32,
) -> Ptr {
    super::vectors::erase_with(
        e,
        this,
        result,
        [first_base, first],
        [last_base, last],
        |e, from, to, dest| {
            typed_call!(
                super::FAMILY,
                0x0065_e260,
                super::unplaced_a_008::copy_58_checked(e, from, to, dest)
            )
        },
        |e, v, from, to| typed_call!(super::FAMILY, 0x0065_df80, destroy_58(e, v, from, to)),
    )
}

// Typed from 0065d980
/// Allocates storage for `count` 0x58-byte vector elements (`_Buy`).
pub fn buy_58(e: &mut Engine, this: Ptr, count: u32) -> bool {
    vector_buy(
        e,
        this,
        count,
        |e, v| typed_call!(super::FAMILY, 0x0065_df60, max_size_58(e, v)),
        |e, a, n| typed_call!(super::FAMILY, 0x0065_dfb0, allocate_58(e, a, n)),
        0x58,
    )
}

// Typed from 0065da00
/// Destroys and releases storage of a 0x58-byte element vector (`_Tidy`).
pub fn tidy_58(e: &mut Engine, this: Ptr) {
    vector_tidy(
        e,
        this,
        |e, v, first, last| typed_call!(super::FAMILY, 0x0065_df80, destroy_58(e, v, first, last)),
        ElementStride::Divide(0x58),
    );
}

// Typed from 0065da80
/// Constructs a checked vector iterator from an element pointer and container, validating bounds
/// and adopting the container proxy.
pub fn iterator_construct_checked(e: &mut Engine, this: Ptr, pointer: u32, vector: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0064_de50,
        super::colours::iterator_construct(e, this)
    );
    if vector == 0
        || e.mem.u32(vector.wrapping_add(VECTOR_FIRST)) > pointer
        || pointer > e.mem.u32(vector.wrapping_add(VECTOR_LAST))
    {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_7c56,
            crate::crt::runtime::invalid_parameter_noinfo(e)
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0044_ac20,
        crate::forms::word_vector::copy_one_word(e, this.addr(), vector)
    );
    e.mem.set_u32(this.addr().wrapping_add(4), pointer);
    this
}

// Typed from 0065dae0
/// Pre-increments a checked 6-byte element iterator after verifying its container and bounds.
pub fn iterator_inc_6(e: &mut Engine, this: Ptr) -> Ptr {
    super::colours::check_iterator(e, this);
    let pointer = e.mem.u32(this.addr().wrapping_add(4));
    e.mem
        .set_u32(this.addr().wrapping_add(4), pointer.wrapping_add(6));
    this
}

// Typed from 0065db40
/// Default-constructs a checked vector iterator: clears the base word and sets `+4` to zero.
pub fn iterator_default_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0064_de50,
        super::colours::iterator_construct(e, this)
    );
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
    this
}

// Typed from 0065db60
/// Destroys a `[first, last)` range of 0x0c-byte elements using the vector's allocator.
pub fn destroy_0c(e: &mut Engine, this: Ptr, first: u32, last: u32) {
    typed_call!(
        super::FAMILY,
        0x0065_e2d0,
        super::unplaced_a_008::destroy_range_c(
            e,
            first,
            last,
            this.addr().wrapping_add(VECTOR_ALLOCATOR)
        )
    );
}

// Typed from 0065db90
/// Returns the maximum capacity of a 0x0c-byte element vector.
pub fn max_size_0c(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e020,
        allocator_max_size_0c(e, this.byte_add(VECTOR_ALLOCATOR))
    )
}

// Typed from 0065dbb0
/// Allocates `count` 0x0c-byte elements via `0065e310`.
pub fn allocate_0c(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e310,
        super::unplaced_a_008::allocate_c(e, count, 0u32)
    )
}

// Typed from 0065dbd0
/// Returns the maximum capacity of an 8-byte element vector.
pub fn max_size_08(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e050,
        allocator_max_size_08(e, this.byte_add(VECTOR_ALLOCATOR))
    )
}

// Typed from 0065dbf0
/// Destroys a `[first, last)` range of 8-byte elements using the vector's allocator.
pub fn destroy_08(e: &mut Engine, this: Ptr, first: u32, last: u32) {
    typed_call!(
        super::FAMILY,
        0x0065_e360,
        super::unplaced_a_008::destroy_range_8(
            e,
            first,
            last,
            this.addr().wrapping_add(VECTOR_ALLOCATOR)
        )
    );
}

// Typed from 0065dc20
/// Allocates `count` 8-byte elements via `0065e3a0`.
pub fn allocate_08(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e3a0,
        super::unplaced_a_008::allocate_8(e, count, 0u32)
    )
}

// Typed from 0065dc40
/// Returns the maximum capacity of a 0x20-byte element vector.
pub fn max_size_20(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e080,
        allocator_max_size_20(e, this.byte_add(VECTOR_ALLOCATOR))
    )
}

// Typed from 0065dc60
/// Destroys a `[first, last)` range of 0x20-byte elements using the vector's allocator.
pub fn destroy_20(e: &mut Engine, this: Ptr, first: u32, last: u32) {
    typed_call!(
        super::FAMILY,
        0x0065_e3f0,
        super::unplaced_a_008::destroy_range_20(
            e,
            first,
            last,
            this.addr().wrapping_add(VECTOR_ALLOCATOR)
        )
    );
}

// Typed from 0065dc90
/// Initializes a container base, allocates its 4-byte proxy node, and links it to `this`.
pub fn construct_container_proxy(e: &mut Engine, this: Ptr, allocator: u32) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    e.with_stack(4, |e, arg_slot| {
        e.mem.set_u32(arg_slot.addr(), allocator);
        typed_call!(
            super::FAMILY,
            0x0065_de30,
            allocator_copy_construct(e, this.byte_add(4), arg_slot.addr())
        );
    });
    let proxy_alloc = this.addr().wrapping_add(4);
    let raw = typed_call!(
        crate::forms::FAMILY,
        0x0044_abd0,
        crate::forms::word_vector::word_allocator_allocate(e, proxy_alloc, 1u32)
    );
    let block = typed_call!(
        crate::pathing::FAMILY,
        0x006e_6da0,
        crate::pathing::placement_new::placement_new(e, 4u32, raw)
    );
    let proxy = if block != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, Ptr::new(block), this.addr())
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(this.addr(), proxy);
    this
}

// Typed from 0065dd50
/// Allocates `count` 0x20-byte elements via `0065e430`.
pub fn allocate_20(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e430,
        super::unplaced_a_008::allocate_20(e, count, 0u32)
    )
}

// Typed from 0065dd70
/// Returns the maximum capacity of a 0x2c-byte element vector.
pub fn max_size_2c(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e0b0,
        allocator_max_size_2c(e, this.byte_add(VECTOR_ALLOCATOR))
    )
}

// Typed from 0065dd90
/// Destroys a `[first, last)` range of 0x2c-byte elements using the vector's allocator.
pub fn destroy_2c(e: &mut Engine, this: Ptr, first: u32, last: u32) {
    typed_call!(
        super::FAMILY,
        0x0065_e480,
        super::unplaced_a_008::destroy_range_2c(
            e,
            first,
            last,
            this.addr().wrapping_add(VECTOR_ALLOCATOR)
        )
    );
}

// Typed from 0065ddc0
/// Allocates `count` 0x2c-byte elements via `0065e4c0`.
pub fn allocate_2c(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e4c0,
        super::unplaced_a_008::allocate_2c(e, count, 0u32)
    )
}

// Typed from 0065dde0
/// Returns the maximum capacity of a 0x34-byte element vector.
pub fn max_size_34(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e0e0,
        allocator_max_size_34(e, this.byte_add(VECTOR_ALLOCATOR))
    )
}

// Typed from 0065de00
/// Destroys a `[first, last)` range of 0x34-byte elements using the vector's allocator.
pub fn destroy_34(e: &mut Engine, this: Ptr, first: u32, last: u32) {
    typed_call!(
        super::FAMILY,
        0x0065_e510,
        super::unplaced_a_008::destroy_range_34(
            e,
            first,
            last,
            this.addr().wrapping_add(VECTOR_ALLOCATOR)
        )
    );
}

// Typed from 0065de30
/// Empty allocator copy constructor; ignores its argument and returns `this`.
pub fn allocator_copy_construct(_e: &mut Engine, this: Ptr, _other: u32) -> Ptr {
    this
}

// Typed from 0065de40
/// Allocates `count` 0x34-byte elements via `0065e550`.
pub fn allocate_34(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e550,
        super::unplaced_a_008::allocate_34(e, count, 0u32)
    )
}

// Typed from 0065de60
/// Returns the maximum capacity of a 0x38-byte element vector.
pub fn max_size_38(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e110,
        allocator_max_size_38(e, this.byte_add(VECTOR_ALLOCATOR))
    )
}

// Typed from 0065de80
/// Destroys a `[first, last)` range of 0x38-byte elements using the vector's allocator.
pub fn destroy_38(e: &mut Engine, this: Ptr, first: u32, last: u32) {
    typed_call!(
        super::FAMILY,
        0x0065_e5a0,
        super::unplaced_a_008::destroy_range_38(
            e,
            first,
            last,
            this.addr().wrapping_add(VECTOR_ALLOCATOR)
        )
    );
}

// Typed from 0065deb0
/// Allocates `count` 0x38-byte elements via `0065e5e0`.
pub fn allocate_38(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e5e0,
        super::unplaced_a_008::allocate_38(e, count, 0u32)
    )
}

// Typed from 0065ded0
/// Builds a checked iterator for `pointer` owned by `this` into `result` and returns `result`.
pub fn make_iterator(e: &mut Engine, this: Ptr, result: Ptr, _base: u32, pointer: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0065_e000,
        iterator_construct_forward(e, result, pointer, this.addr())
    );
    result
}

// Typed from 0065def0
/// Returns the maximum capacity of a 0x1c-byte element vector.
pub fn max_size_1c(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e140,
        allocator_max_size_1c(e, this.byte_add(VECTOR_ALLOCATOR))
    )
}

// Typed from 0065df10
/// Destroys a `[first, last)` range of 0x1c-byte elements using the vector's allocator.
pub fn destroy_1c(e: &mut Engine, this: Ptr, first: u32, last: u32) {
    typed_call!(
        super::FAMILY,
        0x0065_e630,
        super::unplaced_a_008::destroy_range_1c(
            e,
            first,
            last,
            this.addr().wrapping_add(VECTOR_ALLOCATOR)
        )
    );
}

// Typed from 0065df40
/// Allocates `count` 0x1c-byte elements via `0065e670`.
pub fn allocate_1c(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e670,
        super::unplaced_a_008::allocate_1c(e, count, 0u32)
    )
}

// Typed from 0065df60
/// Returns the maximum capacity of a 0x58-byte element vector.
pub fn max_size_58(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e170,
        allocator_max_size_58(e, this.byte_add(VECTOR_ALLOCATOR))
    )
}

// Typed from 0065df80
/// Destroys a `[first, last)` range of 0x58-byte elements using the vector's allocator.
pub fn destroy_58(e: &mut Engine, this: Ptr, first: u32, last: u32) {
    typed_call!(
        super::FAMILY,
        0x0065_e6c0,
        super::unplaced_a_008::destroy_range_58(
            e,
            first,
            last,
            this.addr().wrapping_add(VECTOR_ALLOCATOR)
        )
    );
}

// Typed from 0065dfb0
/// Allocates `count` 0x58-byte elements via `0065e700`.
pub fn allocate_58(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_e700,
        super::unplaced_a_008::allocate_58(e, count, 0u32)
    )
}

// Typed from 0065dfd0
/// Checked iterator `operator!=`: returns 0 when `0065e1a0` (`operator==`) returns non-zero in
/// `AL`, otherwise 1.
pub fn iterator_ne(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    u32::from(!typed_call!(
        super::FAMILY,
        0x0065_e1a0,
        super::unplaced_a_008::iterator_equals(e, this, other)
    ))
}

// Typed from 0065e000
/// Checked iterator constructor wrapper that delegates to `0065da80` and returns `this`.
pub fn iterator_construct_forward(e: &mut Engine, this: Ptr, pointer: u32, vector: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0065_da80,
        iterator_construct_checked(e, this, pointer, vector)
    );
    this
}

// Typed from 0065e020
/// Allocator `max_size()` for 0x0c-byte elements (`0x15555555`).
pub fn allocator_max_size_0c(_e: &mut Engine, _this: Ptr) -> u32 {
    0x1555_5555
}

// Typed from 0065e050
/// Allocator `max_size()` for 8-byte elements (`0x1fffffff`).
pub fn allocator_max_size_08(_e: &mut Engine, _this: Ptr) -> u32 {
    0x1fff_ffff
}

// Typed from 0065e080
/// Allocator `max_size()` for 0x20-byte elements (`0x07ffffff`).
pub fn allocator_max_size_20(_e: &mut Engine, _this: Ptr) -> u32 {
    0x07ff_ffff
}

// Typed from 0065e0b0
/// Allocator `max_size()` for 0x2c-byte elements (`0x05d1745d`).
pub fn allocator_max_size_2c(_e: &mut Engine, _this: Ptr) -> u32 {
    0x05d1_745d
}

// Typed from 0065e0e0
/// Allocator `max_size()` for 0x34-byte elements (`0x04ec4ec4`).
pub fn allocator_max_size_34(_e: &mut Engine, _this: Ptr) -> u32 {
    0x04ec_4ec4
}

// Typed from 0065e110
/// Allocator `max_size()` for 0x38-byte elements (`0x04924924`).
pub fn allocator_max_size_38(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0492_4924
}

// Typed from 0065e140
/// Allocator `max_size()` for 0x1c-byte elements (`0x09249249`).
pub fn allocator_max_size_1c(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0924_9249
}

// Typed from 0065e170
/// Allocator `max_size()` for 0x58-byte elements (`0x02e8ba2e`).
pub fn allocator_max_size_58(_e: &mut Engine, _this: Ptr) -> u32 {
    0x02e8_ba2e
}

/// The 63 functions of `unplaced-a-007`, registered by executable address.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0065_cfb0, destroy_vector_base(Ptr)),
        entry!(0x0065_cfd0, buy_0c(Ptr, u32) -> bool),
        entry!(0x0065_d050, tidy_0c(Ptr)),
        entry!(0x0065_d0d0, buy_10(Ptr, u32) -> bool),
        entry!(0x0065_d150, tidy_10(Ptr)),
        entry!(0x0065_d1c0, buy_08(Ptr, u32) -> bool),
        entry!(0x0065_d240, tidy_08(Ptr)),
        entry!(0x0065_d2b0, buy_20(Ptr, u32) -> bool),
        entry!(0x0065_d330, tidy_20(Ptr)),
        entry!(0x0065_d3a0, construct_vector_base(Ptr, u32) -> Ptr),
        entry!(0x0065_d3e0, buy_2c(Ptr, u32) -> bool),
        entry!(0x0065_d460, tidy_2c(Ptr)),
        entry!(0x0065_d4e0, buy_34(Ptr, u32) -> bool),
        entry!(0x0065_d560, tidy_34(Ptr)),
        entry!(0x0065_d5e0, buy_38(Ptr, u32) -> bool),
        entry!(0x0065_d660, tidy_38(Ptr)),
        entry!(0x0065_d6e0, destroy_container_proxy(Ptr)),
        entry!(0x0065_d740, erase_1c(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x0065_d7e0, buy_1c(Ptr, u32) -> bool),
        entry!(0x0065_d860, tidy_1c(Ptr)),
        entry!(0x0065_d8e0, erase_58(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x0065_d980, buy_58(Ptr, u32) -> bool),
        entry!(0x0065_da00, tidy_58(Ptr)),
        entry!(0x0065_da80, iterator_construct_checked(Ptr, u32, u32) -> Ptr),
        entry!(0x0065_dae0, iterator_inc_6(Ptr) -> Ptr),
        entry!(0x0065_db40, iterator_default_construct(Ptr) -> Ptr),
        entry!(0x0065_db60, destroy_0c(Ptr, u32, u32)),
        entry!(0x0065_db90, max_size_0c(Ptr) -> u32),
        entry!(0x0065_dbb0, allocate_0c(Ptr, u32) -> u32),
        entry!(0x0065_dbd0, max_size_08(Ptr) -> u32),
        entry!(0x0065_dbf0, destroy_08(Ptr, u32, u32)),
        entry!(0x0065_dc20, allocate_08(Ptr, u32) -> u32),
        entry!(0x0065_dc40, max_size_20(Ptr) -> u32),
        entry!(0x0065_dc60, destroy_20(Ptr, u32, u32)),
        entry!(0x0065_dc90, construct_container_proxy(Ptr, u32) -> Ptr),
        entry!(0x0065_dd50, allocate_20(Ptr, u32) -> u32),
        entry!(0x0065_dd70, max_size_2c(Ptr) -> u32),
        entry!(0x0065_dd90, destroy_2c(Ptr, u32, u32)),
        entry!(0x0065_ddc0, allocate_2c(Ptr, u32) -> u32),
        entry!(0x0065_dde0, max_size_34(Ptr) -> u32),
        entry!(0x0065_de00, destroy_34(Ptr, u32, u32)),
        entry!(0x0065_de30, allocator_copy_construct(Ptr, u32) -> Ptr),
        entry!(0x0065_de40, allocate_34(Ptr, u32) -> u32),
        entry!(0x0065_de60, max_size_38(Ptr) -> u32),
        entry!(0x0065_de80, destroy_38(Ptr, u32, u32)),
        entry!(0x0065_deb0, allocate_38(Ptr, u32) -> u32),
        entry!(0x0065_ded0, make_iterator(Ptr, Ptr, u32, u32) -> Ptr),
        entry!(0x0065_def0, max_size_1c(Ptr) -> u32),
        entry!(0x0065_df10, destroy_1c(Ptr, u32, u32)),
        entry!(0x0065_df40, allocate_1c(Ptr, u32) -> u32),
        entry!(0x0065_df60, max_size_58(Ptr) -> u32),
        entry!(0x0065_df80, destroy_58(Ptr, u32, u32)),
        entry!(0x0065_dfb0, allocate_58(Ptr, u32) -> u32),
        entry!(0x0065_dfd0, iterator_ne(Ptr, Ptr) -> u32),
        entry!(0x0065_e000, iterator_construct_forward(Ptr, u32, u32) -> Ptr),
        entry!(0x0065_e020, allocator_max_size_0c(Ptr) -> u32),
        entry!(0x0065_e050, allocator_max_size_08(Ptr) -> u32),
        entry!(0x0065_e080, allocator_max_size_20(Ptr) -> u32),
        entry!(0x0065_e0b0, allocator_max_size_2c(Ptr) -> u32),
        entry!(0x0065_e0e0, allocator_max_size_34(Ptr) -> u32),
        entry!(0x0065_e110, allocator_max_size_38(Ptr) -> u32),
        entry!(0x0065_e140, allocator_max_size_1c(Ptr) -> u32),
        entry!(0x0065_e170, allocator_max_size_58(Ptr) -> u32),
    ]
}
