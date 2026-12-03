use crate::prelude::*;

pub type SignalHandler = Box<dyn Fn() + Send + Sync>;

#[cfg(has_native_signals)]
pub struct TrapHandler;

#[cfg(has_native_signals)]
impl TrapHandler {
    pub unsafe fn new(_macos_use_mach_ports: bool) -> TrapHandler {
        unsafe {
            crate::runtime::vm::sys::capi::wasmtime_init_traps(handle_trap);
        }
        TrapHandler
    }

    pub fn validate_config(&self, _macos_use_mach_ports: bool) {}
}

#[cfg(has_native_signals)]
#[cfg(not(all(windows, target_arch = "x86_64")))]
extern "C" fn handle_trap(pc: usize, fp: usize, has_faulting_addr: bool, faulting_addr: usize) {
    use crate::runtime::vm::traphandlers::{TrapRegisters, TrapTest, tls};

    tls::with(|info| {
        let info = match info {
            Some(info) => info,
            None => return,
        };
        let faulting_addr = if has_faulting_addr {
            Some(faulting_addr)
        } else {
            None
        };
        let regs = TrapRegisters { pc, fp };
        let test = info.test_if_trap(regs, faulting_addr, |_handler| {
            panic!("custom signal handlers are not supported on this platform");
        });
        match test {
            TrapTest::NotWasm => {}
            TrapTest::HandledByEmbedder => unreachable!(),
            TrapTest::Trap(handler) => unsafe { handler.resume_tailcc(0, 0) },
        }
    })
}

#[cfg(all(has_native_signals, windows, target_arch = "x86_64"))]
extern "C" fn handle_trap(
    pc: usize,
    fp: usize,
    has_faulting_addr: bool,
    faulting_addr: usize,
    continuation: &mut super::capi::WasmtimeTrapContinuation,
) -> bool {
    use crate::runtime::vm::traphandlers::{TrapRegisters, TrapTest, tls};

    tls::with(|info| {
        let Some(info) = info else { return false };
        let trap = info.test_if_trap(
            TrapRegisters { pc, fp },
            has_faulting_addr.then_some(faulting_addr),
            |_| panic!("custom signal handlers are not supported on this platform"),
        );
        match trap {
            TrapTest::NotWasm => false,
            TrapTest::HandledByEmbedder => unreachable!(),
            TrapTest::Trap(handler) => {
                continuation.pc = handler.pc;
                continuation.sp = handler.sp;
                continuation.fp = handler.fp;
                true
            }
        }
    })
}

pub fn lazy_per_thread_init() {}
