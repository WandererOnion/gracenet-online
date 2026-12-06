//! Stops repeat appraisals of the same bloodmessage after a relog.
//!
//! The game marks a message as appraised in memory only (item + 0x228), so after a
//! relog it fetches the message again unmarked and lets you rate it again. We keep
//! the rated message keys in a file and set that mark back before the game checks it.

use std::{collections::HashSet, fs::OpenOptions, io::Write, mem::transmute, sync::Mutex};

use pelite::pattern::Atom;
use pelite::pe::{Pe, PeView};
use retour::static_detour;

use crate::InitError;

// Start of the game's "appraise bloodmessage" function (CSNetBloodMessageDb).
const APPRAISE_PATTERN: &[Atom] = pelite::pattern!(
    "48 8B C4 57 41 56 41 57 48 83 EC 60 48 C7 40 C0 FE FF FF FF 48 89 58 08 48 89 68 10 48 89 70 18 45 0F B6 F1 41 0F B6 E8 48 8B FA 48 8B D9 E8 ? ? ? ? 84 C0 0F 84 ? ? ? ? 48 8B 05 ? ? ? ? 48 85 C0"
);
// Builds the message snapshot (incl. the appraised mark) that the world/menu uses.
const PUBLISH_PATTERN: &[Atom] = pelite::pattern!(
    "48 85 D2 0F 84 ? ? ? ? 55 48 8B EC 48 83 EC 50 4C 8B 42 10 45 33 D2 48 8B 05 ? ? ? ? B9 FE FF 00 00"
);
// `mov rax, [rip+disp]` loading the message db holder; disp32 sits here.
const HOLDER_DISP_OFFSET: usize = 0x3e;
const EVALUATED_OFFSET: usize = 0x228;
// shortcut: one file per game folder, not per character or Steam account; key it by SteamID if people share a PC.
const RATED_FILE: &str = "gracenet-rated.txt";

type Key = (u32, u32, u32);

static_detour! {
    static APPRAISE: fn(*const u32, *const u32, u8, u8);
    static PUBLISH: fn(usize, usize);
}

static RATED: Mutex<Option<HashSet<Key>>> = Mutex::new(None);
static mut HOLDER: usize = 0;

fn parse(text: &str) -> HashSet<Key> {
    text.lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace().map(|v| v.parse::<u32>().ok());
            Some((it.next()??, it.next()??, it.next()??))
        })
        .collect()
}

fn format(k: Key) -> String {
    format!("{} {} {}\n", k.0, k.1, k.2)
}

/// Same walk the game does: holder -> +0x78 -> +0x78 is the list sentinel, node+0x10 -> item.
unsafe fn find_item(key: Key) -> Option<*mut u8> {
    let holder = *(HOLDER as *const usize);
    if holder == 0 {
        return None;
    }
    let db = *((holder + 0x78) as *const usize);
    let sentinel = *((db + 0x78) as *const usize);
    let mut node = *(sentinel as *const usize);
    while node != sentinel {
        let item = **((node + 0x10) as *const *const usize) as *mut u8;
        let ids = item.add(8) as *const u32;
        if (*ids, *ids.add(1), *ids.add(2)) == key {
            return Some(item);
        }
        node = *(node as *const usize);
    }
    None
}

fn find(module: &PeView, pattern: &[Atom], name: &'static str) -> Result<usize, InitError> {
    let mut matches = [0u32; 1];
    if !module.scanner().finds_code(pattern, &mut matches) {
        return Err(InitError::FlakyPattern(name));
    }
    Ok(module.rva_to_va(matches[0]).map_err(InitError::AddressConversion)? as usize)
}

pub fn hook(module: &PeView) -> Result<(), InitError> {
    let va = find(module, APPRAISE_PATTERN, "APPRAISE_PATTERN")?;
    let publish_va = find(module, PUBLISH_PATTERN, "PUBLISH_PATTERN")?;

    unsafe {
        let disp = *((va + HOLDER_DISP_OFFSET) as *const i32);
        HOLDER = (va + HOLDER_DISP_OFFSET + 4).wrapping_add_signed(disp as isize);

        *RATED.lock().unwrap() = Some(parse(&std::fs::read_to_string(crate::own_dir().join(RATED_FILE)).unwrap_or_default()));

        APPRAISE
            .initialize(transmute(va), |id: *const u32, ids: *const u32, good: u8, poor: u8| {
                let key = (*id, *ids, *ids.add(1));
                let item = find_item(key);
                let mut rated = RATED.lock().unwrap();
                let set = rated.get_or_insert_with(HashSet::new);

                if let Some(item) = item {
                    let flag = item.add(EVALUATED_OFFSET) as *mut u32;
                    if *flag == 0 && set.contains(&key) {
                        tracing::info!("Blocked repeat appraisal of {key:?}");
                        *flag = 1;
                    }
                }

                let state = |i: *mut u8| (*(i.add(0x38) as *const u16), *(i.add(0x3a) as *const u16), *(i.add(EVALUATED_OFFSET) as *const u32));
                let before = item.map(|i| state(i));

                APPRAISE.call(id, ids, good, poor);

                tracing::info!(
                    "Appraise key={key:?} good={good} poor={poor} found={} saved={} (good,poor,flag) before={before:?} after={:?}",
                    item.is_some(), set.contains(&key), item.map(|i| state(i))
                );

                if let Some(item) = item {
                    if *(item.add(EVALUATED_OFFSET) as *const u32) != 0 && set.insert(key) {
                        let _ = OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open(crate::own_dir().join(RATED_FILE))
                            .and_then(|mut f| f.write_all(format(key).as_bytes()));
                    }
                }
            })?
            .enable()?;

        // Mark saved messages as appraised before the game shows them, so the menu hides Appraise.
        PUBLISH
            .initialize(transmute(publish_va), |this: usize, entry: usize| {
                if entry != 0 {
                    let item = *((entry + 0x10) as *const usize) as *mut u8;
                    if !item.is_null() {
                        let ids = item.add(8) as *const u32;
                        let key = (*ids, *ids.add(1), *ids.add(2));
                        let flag = item.add(EVALUATED_OFFSET) as *mut u32;
                        if *flag == 0 && RATED.lock().unwrap().as_ref().is_some_and(|s| s.contains(&key)) {
                            tracing::info!("Restored appraised mark on {key:?}");
                            *flag = 1;
                        }
                    }
                }
                PUBLISH.call(this, entry)
            })?
            .enable()?;
    }

    tracing::info!("Hooked appraise");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rated_file_roundtrip() {
        let text = format((1, 2, 3)) + "junk\n" + &format((4, 5, 4294967295));
        let set = parse(&text);
        assert_eq!(set.len(), 2);
        assert!(set.contains(&(1, 2, 3)) && set.contains(&(4, 5, u32::MAX)));
    }
}
