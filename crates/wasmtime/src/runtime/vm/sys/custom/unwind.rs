use crate::prelude::*;

#[cfg(all(has_virtual_memory, windows, target_arch = "x86_64"))]
unsafe extern "C" {
    fn wasmtime_register_unwind(text: *const u8, table: *const u8, len: usize) -> i32;
    fn wasmtime_unregister_unwind(table: *const u8);
}

#[cfg(all(has_virtual_memory, windows, target_arch = "x86_64"))]
pub struct UnwindRegistration {
    table: usize,
}

#[cfg(all(has_virtual_memory, windows, target_arch = "x86_64"))]
impl UnwindRegistration {
    pub const SECTION_NAME: &'static str = ".pdata";

    pub unsafe fn new(base_address: *const u8, table: *const u8, len: usize) -> Result<Self> {
        super::cvt(unsafe { wasmtime_register_unwind(base_address, table, len) })?;
        Ok(Self {
            table: table.expose_provenance(),
        })
    }
}

#[cfg(all(has_virtual_memory, windows, target_arch = "x86_64"))]
impl Drop for UnwindRegistration {
    fn drop(&mut self) {
        unsafe { wasmtime_unregister_unwind(core::ptr::with_exposed_provenance(self.table)) };
    }
}

#[cfg(not(all(has_virtual_memory, windows, target_arch = "x86_64")))]
pub struct UnwindRegistration {}

#[cfg(not(all(has_virtual_memory, windows, target_arch = "x86_64")))]
impl UnwindRegistration {
    pub const SECTION_NAME: &'static str = ".eh_frame";

    pub unsafe fn new(
        _base_address: *const u8,
        _unwind_info: *const u8,
        _unwind_len: usize,
    ) -> Result<UnwindRegistration> {
        Ok(UnwindRegistration {})
    }
}
