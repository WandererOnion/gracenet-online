//! Starts eldenring.exe (without EAC), loads Seamless Co-op first, then GraceNet.
//! Keep this executable in the Game folder next to eldenring.exe.
#![windows_subsystem = "windows"]

use std::{ffi::c_void, os::windows::ffi::OsStrExt, path::{Path, PathBuf}};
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

const SEAMLESS_DLL: &str = r"SeamlessCoop\ersc.dll";
const CLIENT_DLL: &str = "gracenet_client.dll";
const LAUNCHER_CONFIG: &str = "gracenet_launcher.toml";
const DEFAULT_PLUGIN_DIR: &str = "GraceNet";

fn main() {
    if let Err(error) = run() {
        unsafe { MessageBoxW(None, &HSTRING::from(error), w!("GraceNet"), MB_ICONERROR) };
    }
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}

/// Read the launcher-specific plugin directory. A missing file keeps the upstream
/// default (Game\\GraceNet); relative paths are resolved from the Game directory.
fn configured_plugin_dir(game: &Path) -> Result<PathBuf, String> {
    let config_path = game.join(LAUNCHER_CONFIG);
    let contents = match std::fs::read_to_string(&config_path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(game.join(DEFAULT_PLUGIN_DIR));
        }
        Err(error) => {
            return Err(format!("Could not read {}: {error}", config_path.display()));
        }
    };

    let raw_value = contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .find_map(|line| {
            let (key, value) = line.split_once('=')?;
            (key.trim() == "plugin_dir").then_some(value.trim())
        })
        .ok_or_else(|| {
            format!(
                "{} must contain plugin_dir = 'path'.",
                config_path.display()
            )
        })?;

    let path_text = raw_value
        .strip_prefix('\'')
        .and_then(|value| value.split_once('\'').map(|(path, _)| path))
        .or_else(|| {
            raw_value
                .strip_prefix('"')
                .and_then(|value| value.split_once('"').map(|(path, _)| path))
        })
        .ok_or_else(|| {
            format!(
                "The plugin_dir value in {} must be quoted.",
                config_path.display()
            )
        })?;

    if path_text.trim().is_empty() {
        return Err("plugin_dir cannot be empty.".to_string());
    }

    let path = PathBuf::from(path_text);
    Ok(if path.is_absolute() { path } else { game.join(path) })
}

fn run() -> std::result::Result<(), String> {
    let launcher = std::env::current_exe().map_err(|error| error.to_string())?;
    let game = launcher
        .parent()
        .ok_or_else(|| "Could not determine the Game folder.".to_string())?
        .to_path_buf();
    let exe = game.join("eldenring.exe");
    let plugin_dir = configured_plugin_dir(&game)?;

    for (label, path) in [
        ("eldenring.exe", exe.as_path()),
        (SEAMLESS_DLL, game.join(SEAMLESS_DLL).as_path()),
        (CLIENT_DLL, plugin_dir.join(CLIENT_DLL).as_path()),
    ] {
        if !path.is_file() {
            return Err(format!(
                "Missing {}. Check the Game folder and {}.",
                path.display(),
                LAUNCHER_CONFIG
            ));
        }
        let _ = label;
    }

    // Run eldenring.exe directly (no EAC) without Steam relaunching it.
    std::env::set_var("SteamAppId", "1245620");
    std::env::set_var("SteamGameId", "1245620");
    unsafe { launch(&exe, &game, &plugin_dir) }
        .map_err(|error| format!("Could not start the game: {error}"))
}

/// Load extra DLLs from plugin_dir\\mods and its direct subfolders, sorted by path.
fn mod_dlls(mods: &Path) -> Vec<PathBuf> {
    let list = |dir: &Path| {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .collect();
        entries.sort();
        entries
    };
    let is_dll = |path: &PathBuf| {
        path.extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("dll"))
    };

    let mut output = Vec::new();
    for path in list(mods) {
        if path.is_dir() {
            output.extend(
                list(&path)
                    .into_iter()
                    .filter(|file| file.is_file() && is_dll(file)),
            );
        } else if is_dll(&path) {
            output.push(path);
        }
    }
    output
}

unsafe fn launch(exe: &Path, game: &Path, plugin_dir: &Path) -> Result<()> {
    let startup = STARTUPINFOW {
        cb: size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut process = PROCESS_INFORMATION::default();
    let mut command_line = wide(exe);

    CreateProcessW(
        PCWSTR(command_line.as_ptr()),
        Some(PWSTR(command_line.as_mut_ptr())),
        None,
        None,
        false,
        CREATE_SUSPENDED,
        None,
        PCWSTR(wide(game).as_ptr()),
        &startup,
        &mut process,
    )?;

    let load_library = GetProcAddress(GetModuleHandleW(w!("kernel32.dll"))?, s!("LoadLibraryW"))
        .ok_or_else(windows::core::Error::from_win32)?;

    let dlls = std::iter::once(game.join(SEAMLESS_DLL))
        .chain(std::iter::once(plugin_dir.join(CLIENT_DLL)))
        .chain(mod_dlls(&plugin_dir.join("mods")));

    let mut result = Ok(());
    for dll in dlls {
        if let Err(error) = inject(process.hProcess, load_library as usize, &dll) {
            result = Err(error);
            break;
        }
    }

    match result {
        Ok(()) => {
            ResumeThread(process.hThread);
        }
        Err(_) => {
            let _ = TerminateProcess(process.hProcess, 1);
        }
    }

    let _ = CloseHandle(process.hThread);
    let _ = CloseHandle(process.hProcess);
    result
}

unsafe fn inject(
    process: windows::Win32::Foundation::HANDLE,
    load_library: usize,
    dll: &Path,
) -> Result<()> {
    let path = wide(dll);
    let bytes = path.len() * 2;
    let memory = VirtualAllocEx(
        process,
        None,
        bytes,
        MEM_COMMIT | MEM_RESERVE,
        PAGE_READWRITE,
    );
    if memory.is_null() {
        return Err(windows::core::Error::from_win32());
    }

    WriteProcessMemory(
        process,
        memory,
        path.as_ptr() as *const c_void,
        bytes,
        None,
    )?;

    let thread = CreateRemoteThread(
        process,
        None,
        0,
        Some(std::mem::transmute::<
            usize,
            unsafe extern "system" fn(*mut c_void) -> u32,
        >(load_library)),
        Some(memory),
        0,
        None,
    )?;

    let waited = WaitForSingleObject(thread, 30_000);
    let mut exit_code = 0u32;
    let _ = GetExitCodeThread(thread, &mut exit_code);
    let _ = CloseHandle(thread);

    if waited != WAIT_OBJECT_0 || exit_code == 0 {
        return Err(windows::core::Error::new(
            windows::core::HRESULT(-1),
            format!("could not load {}", dll.display()),
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launcher_uses_game_gracenet_folder_by_default() {
        let game = Path::new(r"C:\ELDEN RING\Game");
        assert_eq!(
            configured_plugin_dir_from_contents(None, game),
            game.join("GraceNet")
        );
    }

    #[test]
    fn launcher_accepts_absolute_plugin_directory() {
        let game = Path::new(r"C:\ELDEN RING\Game");
        let path = parse_plugin_dir("plugin_dir = 'D:/Mods/GraceNet'", game).unwrap();
        assert_eq!(path, PathBuf::from("D:/Mods/GraceNet"));
    }

    #[test]
    fn launcher_resolves_relative_plugin_directory_from_game_folder() {
        let game = Path::new(r"C:\ELDEN RING\Game");
        let path = parse_plugin_dir("plugin_dir = 'Mods/GraceNet'", game).unwrap();
        assert_eq!(path, game.join("Mods/GraceNet"));
    }

    fn configured_plugin_dir_from_contents(contents: Option<&str>, game: &Path) -> PathBuf {
        contents
            .and_then(|value| parse_plugin_dir(value, game).ok())
            .unwrap_or_else(|| game.join(DEFAULT_PLUGIN_DIR))
    }

    fn parse_plugin_dir(contents: &str, game: &Path) -> Result<PathBuf, String> {
        let raw_value = contents
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .find_map(|line| {
                let (key, value) = line.split_once('=')?;
                (key.trim() == "plugin_dir").then_some(value.trim())
            })
            .ok_or_else(|| "Missing plugin_dir setting.".to_string())?;

        let path_text = raw_value
            .strip_prefix('\'')
            .and_then(|value| value.split_once('\'').map(|(path, _)| path))
            .or_else(|| {
                raw_value
                    .strip_prefix('"')
                    .and_then(|value| value.split_once('"').map(|(path, _)| path))
            })
            .ok_or_else(|| "plugin_dir must be quoted.".to_string())?;

        if path_text.trim().is_empty() {
            return Err("plugin_dir cannot be empty.".to_string());
        }

        let path = PathBuf::from(path_text);
        Ok(if path.is_absolute() { path } else { game.join(path) })
    }
}
