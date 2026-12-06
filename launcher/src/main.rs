//! Starts eldenring.exe (without EAC) and loads Seamless Co-op + GraceNet into it.
//! Lives in the Game folder next to eldenring.exe, like ersc_launcher.exe. Nothing loads unless you run this.
#![windows_subsystem = "windows"]

use std::{ffi::c_void, os::windows::ffi::OsStrExt, path::Path};
use windows::{
    core::{s, w, Result, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::{CloseHandle, WAIT_OBJECT_0},
        System::{
            Diagnostics::Debug::WriteProcessMemory,
            LibraryLoader::{GetModuleHandleW, GetProcAddress},
            Memory::{VirtualAllocEx, MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE},
            Threading::*,
        },
        UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR},
    },
};

const DLLS: [&str; 2] = [r"SeamlessCoop\ersc.dll", r"GraceNet\gracenet_client.dll"];

fn main() {
    if let Err(e) = run() {
        unsafe { MessageBoxW(None, &HSTRING::from(e), w!("GraceNet"), MB_ICONERROR) };
    }
}

fn wide(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain([0]).collect()
}

fn run() -> std::result::Result<(), String> {
    let game = std::env::current_exe().map_err(|e| e.to_string())?.parent().unwrap().to_path_buf();
    let exe = game.join("eldenring.exe");
    for f in std::iter::once("eldenring.exe").chain(DLLS) {
        if !game.join(f).exists() {
            return Err(format!("Missing {f}.\nPut gracenet_launcher.exe in the ELDEN RING\\Game folder."));
        }
    }
    // Run eldenring.exe directly (no EAC) without Steam relaunching it.
    std::env::set_var("SteamAppId", "1245620");
    std::env::set_var("SteamGameId", "1245620");
    unsafe { launch(&exe, &game) }.map_err(|e| format!("Could not start the game: {e}"))
}

/// Every .dll in GraceNet\mods and in its direct subfolders (e.g. mods\FullDrop\full_drop.dll), sorted.
fn mod_dlls(mods: &Path) -> Vec<std::path::PathBuf> {
    let list = |dir: &Path| {
        let mut v: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
        v.sort();
        v
    };
    let is_dll = |p: &std::path::PathBuf| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("dll"));
    let mut out = Vec::new();
    for p in list(mods) {
        if p.is_dir() {
            out.extend(list(&p).into_iter().filter(|f| f.is_file() && is_dll(f)));
        } else if is_dll(&p) {
            out.push(p);
        }
    }
    out
}

unsafe fn launch(exe: &Path, game: &Path) -> Result<()> {
    let si = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..Default::default() };
    let mut pi = PROCESS_INFORMATION::default();
    let mut cmd = wide(exe);
    CreateProcessW(
        PCWSTR(cmd.as_ptr()),
        Some(PWSTR(cmd.as_mut_ptr())),
        None,
        None,
        false,
        CREATE_SUSPENDED,
        None,
        PCWSTR(wide(game).as_ptr()),
        &si,
        &mut pi,
    )?;
    let load = GetProcAddress(GetModuleHandleW(w!("kernel32.dll"))?, s!("LoadLibraryW")).unwrap();
    let mut res = Ok(());
    let dlls = DLLS.iter().map(|d| game.join(d)).chain(mod_dlls(&game.join(r"GraceNet\mods")));
    for dll in dlls {
        if let Err(e) = inject(pi.hProcess, load as usize, &dll) {
            res = Err(e);
            break;
        }
    }
    match res {
        Ok(()) => {
            ResumeThread(pi.hThread);
        }
        Err(_) => {
            let _ = TerminateProcess(pi.hProcess, 1);
        }
    }
    let _ = CloseHandle(pi.hThread);
    let _ = CloseHandle(pi.hProcess);
    res
}

unsafe fn inject(process: windows::Win32::Foundation::HANDLE, load: usize, dll: &Path) -> Result<()> {
    let path = wide(dll);
    let bytes = path.len() * 2;
    let mem = VirtualAllocEx(process, None, bytes, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if mem.is_null() {
        return Err(windows::core::Error::from_win32());
    }
    WriteProcessMemory(process, mem, path.as_ptr() as *const c_void, bytes, None)?;
    let thread = CreateRemoteThread(
        process,
        None,
        0,
        Some(std::mem::transmute::<usize, unsafe extern "system" fn(*mut c_void) -> u32>(load)),
        Some(mem),
        0,
        None,
    )?;
    let waited = WaitForSingleObject(thread, 30_000);
    let mut code = 0u32;
    let _ = windows::Win32::System::Threading::GetExitCodeThread(thread, &mut code);
    let _ = CloseHandle(thread);
    if waited != WAIT_OBJECT_0 || code == 0 {
        return Err(windows::core::Error::new(
            windows::core::HRESULT(-1),
            format!("could not load {}", dll.display()),
        ));
    }
    Ok(())
}
