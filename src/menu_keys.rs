use crate::ShortcutAction;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT};

fn down(vk: u16) -> bool {
    (unsafe { GetKeyState(i32::from(vk)) } as u16 & 0x8000) != 0
}

/// Menu-related accelerators (new window, print, find, zoom, fullscreen, delete data).
pub fn menu_shortcut(vkey: u32) -> Option<ShortcutAction> {
    let ctrl = down(VK_CONTROL.0);
    let shift = down(VK_SHIFT.0);
    let alt = down(VK_MENU.0);
    if alt {
        return None;
    }
    let cmd = match (ctrl, shift, vkey) {
        (false, false, 0x7A) => "fullscreen",
        (true, false, 0x4E) => "new_window",
        (true, true, 0x4E) => "new_private_window",
        (true, false, 0x50) => "print",
        (true, false, 0x46) => "find_open",
        (true, true, 0x2E) => "confirm_delete_browsing_data",
        (true, _, 0xBB | 0x6B) => "zoom_in",
        (true, _, 0xBD | 0x6D) => "zoom_out",
        (true, _, 0x30 | 0x60) => "zoom_reset",
        _ => return None,
    };
    Some(ShortcutAction::Menu(cmd))
}
