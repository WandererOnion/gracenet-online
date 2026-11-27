use std::sync::atomic::{AtomicU32, Ordering};

use windows::core::PCSTR;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, RtlCaptureStackBackTrace, EXCEPTION_POINTERS,
};
use windows::Win32::System::LibraryLoader::{
    GetModuleFileNameA, GetModuleHandleExA, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
    GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
};

static LOGGED: AtomicU32 = AtomicU32::new(0);

/// Logs fatal-looking exceptions (code + module + offset) so native crashes leave a trace in
/// gracenet-client.log. Panics are already logged by the panic hook.
pub unsafe fn hook() {
    AddVectoredExceptionHandler(1, Some(handler));
}

unsafe extern "system" fn handler(info: *mut EXCEPTION_POINTERS) -> i32 {
    let record = &*(*info).ExceptionRecord;
    let code = record.ExceptionCode.0 as u32;
    // Only errors (0xC...), and cap it since the game may handle some itself.
    if code & 0xF000_0000 == 0xC000_0000 && LOGGED.fetch_add(1, Ordering::Relaxed) < 10 {
        let (name, offset) = locate(record.ExceptionAddress as usize);
        let detail = if code == 0xC000_0005 && record.NumberParameters >= 2 {
            format!(" ({} 0x{:x})", ["read", "write"].get(record.ExceptionInformation[0]).unwrap_or(&"exec"), record.ExceptionInformation[1])
        } else {
            String::new()
        };
        tracing::error!("Exception 0x{code:08x} at {name}+0x{offset:x}{detail}");
    }
    0 // EXCEPTION_CONTINUE_SEARCH
}

/// Module name and offset for a code address, e.g. ("eldenring.exe", 0x1ebcef9).
unsafe fn locate(addr: usize) -> (String, usize) {
    let mut module = HMODULE::default();
    let mut name = [0u8; 260];
    if GetModuleHandleExA(
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
        PCSTR(addr as *const u8),
        &mut module,
    )
    .is_err()
    {
        return ("?".into(), addr);
    }
    GetModuleFileNameA(Some(module), &mut name);
    let name = String::from_utf8_lossy(&name);
    let name = name.trim_end_matches('\0').rsplit(['\\', '/']).next().unwrap_or("?").to_string();
    (name, addr - module.0 as usize)
}

/// Who called us: the first stack frames outside our own DLL, for the log.
pub fn callers() -> String {
    let mut frames = [std::ptr::null_mut(); 24];
    let n = unsafe { RtlCaptureStackBackTrace(1, &mut frames, None) } as usize;
    frames[..n]
        .iter()
        .map(|&f| unsafe { locate(f as usize) })
        .filter(|(name, _)| !name.starts_with("gracenet"))
        .take(6)
        .map(|(name, offset)| format!("{name}+0x{offset:x}"))
        .collect::<Vec<_>>()
        .join(" <- ")
}
