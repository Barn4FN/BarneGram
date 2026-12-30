#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

mod ayu;
mod chat_grid;
mod language;
mod notifications;
mod recent_posts;
mod updates;

#[repr(C)]
struct Bytes {
    data: *const u8,
    size: usize,
}

impl Bytes {
    // All byte buffers are borrowed for one synchronous call from Qt.
    unsafe fn read(&self) -> &[u8] {
        if self.size == 0 || self.size > isize::MAX as usize || self.data.is_null() {
            return &[];
        }
        // SAFETY: the calling QByteArray outlives this call and is not modified.
        unsafe { core::slice::from_raw_parts(self.data, self.size) }
    }
}
