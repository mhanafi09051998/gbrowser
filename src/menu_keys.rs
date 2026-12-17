use crate::ui::UiCommand;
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
    if ctrl && shift && vkey == 0x45 {
        return Some(ShortcutAction::TogglePanel("extensions"));
    }
    if ctrl && shift && vkey == 0x56 {
        return Some(ShortcutAction::TogglePanel("vault"));
    }
    let cmd = match (ctrl, shift, vkey) {
        (false, false, 0x7A) => UiCommand::Fullscreen,
        (true, false, 0x4E) => UiCommand::NewWindow,
        (true, true, 0x4E) => UiCommand::NewPrivateWindow,
        (true, false, 0x50) => UiCommand::Print,
        (true, false, 0x46) => UiCommand::FindOpen,
        (true, true, 0x2E) => UiCommand::ConfirmDeleteBrowsingData,
        (true, _, 0xBB | 0x6B) => UiCommand::ZoomIn,
        (true, _, 0xBD | 0x6D) => UiCommand::ZoomOut,
        (true, _, 0x30 | 0x60) => UiCommand::ZoomReset,
        _ => return None,
    };
    Some(ShortcutAction::Menu(cmd))
}
