#![recursion_limit = "10000"]
pub mod config;
mod crash;
mod eac;
mod p2p;
mod singleton;
mod sodium;
mod steam;
mod system;
mod task;
mod winhttp;

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::thread::sleep;
use std::{sync::Arc, thread::spawn, time::Duration};

pub use config::Config;
use pelite::pe::PeView;
use singleton::get_instance;
use steamworks::Client;
use steamworks_sys::{
    SteamAPI_ISteamNetworkingMessages_AcceptSessionWithUser,
    SteamAPI_SteamNetworkingMessages_SteamAPI_v002, SteamNetworkingMessagesSessionRequest_t,
};
use system::wait_for_system_init;
use task::CSTaskImp;
use thiserror::Error;
use tracing_panic::panic_hook;
use windows::core::PCSTR;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleA};

#[cfg(feature = "eldenring")]
const APP_ID: u32 = 1245620;
#[cfg(feature = "armoredcore6")]
const APP_ID: u32 = 1888160;

/// Resolve the directory containing this DLL, rather than relying on the game's
/// current working directory (which ME3 sets to the directory containing eldenring.exe).
#[cfg(not(feature = "lib"))]
fn module_directory(hmodule: usize) -> Option<PathBuf> {
    // Windows paths can exceed MAX_PATH. Use the extended-length path limit as the buffer size.
    let mut buffer = vec![0u16; 32_768];
    let length = unsafe {
        GetModuleFileNameW(Some(HMODULE(hmodule as _)), &mut buffer)
    };

    if length == 0 || length as usize >= buffer.len() {
        return None;
    }

    let module_path = PathBuf::from(OsString::from_wide(&buffer[..length as usize]));
    module_path.parent().map(PathBuf::from)
}

/// Init for hooks and the like such that others can embed the client as a library.
pub unsafe fn init(config: Config) {
    let config = Arc::new(config);
    tracing::debug!("Initing {config:#?}");

    // Who the fuck are we
    let module = unsafe {
        PeView::module(GetModuleHandleA(PCSTR(std::ptr::null())).unwrap().0 as *const u8)
    };

    // Disable EAC but trick the game into thinking it is running so that we can connect to
    // a server.
    eac::hook();

    // Hook winhttp to forward the websocket upgrade request somewhere else.
    winhttp::hook(config.clone()).expect("Could not set up WinHTTP hooks");

    // Hook sodium's kx key derive to swap the pre-shared keys that normally come from Data0's
    // other/network/ folder.
    sodium::hook(&module, config.clone()).expect("Could not set up sodium hooks");

    // Spin up thread to wait for CSTaskImp to be initialized, then register a
    // task for our own message pump, such that it runs in lock-step with the
    // game's packet poll.
    spawn(move || {
        wait_for_system_init(&module, Duration::from_secs(30)).unwrap();

        // Seamless Co-op owns P2P and has already patched what we would hook.
        if unsafe { GetModuleHandleA(PCSTR(c"ersc.dll".as_ptr() as *const u8)) }.is_ok() {
            tracing::info!("Seamless Co-op detected, skipping p2p swap");
            unsafe { eac::skip_peer_id_timeout() };
            return;
        }

        // Handle any message session requests.
        steam::register_callback(1251, |request: &SteamNetworkingMessagesSessionRequest_t| {
            tracing::info!("SteamNetworkingMessagesSessionRequest.");

            let remote = unsafe { request.m_identityRemote.__bindgen_anon_1.m_steamID64 };
            if !SteamAPI_ISteamNetworkingMessages_AcceptSessionWithUser(
                SteamAPI_SteamNetworkingMessages_SteamAPI_v002(),
                &request.m_identityRemote,
            ) {
                tracing::error!("Could not accept messaging session");
            }
        });

        // Set up the p2p swap
        let (steam, _) = Client::init_app(APP_ID).expect("Could not initialize steam");
        p2p::hook(&module, steam).expect("Could not set up p2p swap");
    });
}

#[no_mangle]
#[cfg(not(feature = "lib"))]
pub unsafe extern "C" fn DllMain(hmodule: usize, reason: u32) -> bool {
    if reason == 1 {
        let plugin_dir = module_directory(hmodule)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));

        // Read settings before creating the subscriber: disabled logging must not create
        // a log file or install diagnostic exception/panic hooks.
        let config = config::read_config_file(&plugin_dir).unwrap_or_default();

        if config.enable_logging {
            std::panic::set_hook(Box::new(panic_hook));
            let appender =
                tracing_appender::rolling::never(&plugin_dir, "gracenet-client.log");
            tracing_subscriber::fmt().with_writer(appender).init();
            crash::hook();
        }

        init(config);
    }

    true
}

#[derive(Debug, Error)]
pub enum InitError {
    #[error("Could not find instruction pattern or found multiple instances. pattern = {0}")]
    FlakyPattern(&'static str),

    #[error("Could not convert between RVA and VA. {0}")]
    AddressConversion(pelite::Error),

    #[error("Could not convert find import. import = {0}")]
    MissingImport(&'static str),

    #[error("Windows error. {0}")]
    Windows(#[from] windows::core::Error),

    #[error("Retour error. {0}")]
    Retour(#[from] retour::Error),

    #[error("Steam. {0}")]
    Steam(#[from] steamworks::SteamError),
}
