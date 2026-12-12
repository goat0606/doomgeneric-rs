//! `m_menu.c`: the full menu system — tables, `M_Init`, `M_Ticker`,
//! `M_Responder`, `M_Drawer`, and every routine/drawer. The C's static
//! `menu_t`/`menuitem_t` tables become runtime `MenuDef`s (M_Init mutates
//! them for commercial/episode versions), and the C's function pointers
//! become the `MenuRoutine`/`DrawFn`/`MsgRoutine` enums.

use crate::engine::Engine;
use crate::game::{
    Event, EV_JOYSTICK, EV_KEYDOWN, EV_MOUSE, EV_QUIT, GA_LOADGAME, GA_NEWGAME, GA_SAVEGAME,
    GA_SCREENSHOT, GS_LEVEL,
};
use crate::Platform;

// m_controls.c's key_menu_* values.
pub const KEY_MENU_ACTIVATE: i32 = 27; // KEY_ESCAPE
pub const KEY_MENU_UP: i32 = 0xAD;
pub const KEY_MENU_DOWN: i32 = 0xAF;
pub const KEY_MENU_LEFT: i32 = 0xAC;
pub const KEY_MENU_RIGHT: i32 = 0xAE;
pub const KEY_MENU_BACK: i32 = 0x7F; // KEY_BACKSPACE
pub const KEY_MENU_FORWARD: i32 = 13; // KEY_ENTER
pub const KEY_MENU_CONFIRM: i32 = b'y' as i32;
pub const KEY_MENU_ABORT: i32 = b'n' as i32;
pub const KEY_MENU_HELP: i32 = 0x80 + 0x3B; // F1
pub const KEY_MENU_SAVE: i32 = 0x80 + 0x3C; // F2
pub const KEY_MENU_LOAD: i32 = 0x80 + 0x3D; // F3
pub const KEY_MENU_VOLUME: i32 = 0x80 + 0x3E; // F4
pub const KEY_MENU_DETAIL: i32 = 0x80 + 0x3F; // F5
pub const KEY_MENU_QSAVE: i32 = 0x80 + 0x40; // F6
pub const KEY_MENU_ENDGAME: i32 = 0x80 + 0x41; // F7
pub const KEY_MENU_MESSAGES: i32 = 0x80 + 0x42; // F8
pub const KEY_MENU_QLOAD: i32 = 0x80 + 0x43; // F9
pub const KEY_MENU_QUIT: i32 = 0x80 + 0x44; // F10
pub const KEY_MENU_GAMMA: i32 = 0x80 + 0x57; // F11
pub const KEY_MENU_INSCREEN: i32 = b'=' as i32;
pub const KEY_MENU_DECScreen: i32 = b'-' as i32;
pub const KEY_MENU_SCREENSHOT: i32 = 0; // never fires
// IsNullKey (m_menu.c): PAUSE / CAPSLOCK / SCRLCK / NUMLOCK.
const KEY_PAUSE: i32 = 0xFF;
const KEY_CAPSLOCK: i32 = 0x3A;
const KEY_SCRLCK: i32 = 0x46;
const KEY_NUMLOCK: i32 = 0x45;

const SAVESTRINGSIZE: usize = 24;
const HU_FONTSTART: u8 = b'!';
const HU_FONTSIZE: usize = 63;
const LINEHEIGHT: i32 = 16;
const SKULLXOFF: i32 = -32;
const LOAD_END: usize = 6;

// sfx ids (sounds.h).
const SFX_PISTOL: i32 = 1;
const SFX_PSTOP: i32 = 19;
const SFX_STNMOV: i32 = 22;
const SFX_SWATCHN: i32 = 23;
const SFX_SWATCHX: i32 = 24;
const SFX_OOF: i32 = 34;

// m_menu.c's quitsounds / quitsounds2.
const QUIT_SOUNDS: [i32; 8] = [57, 26, 27, 31, 35, 36, 38, 52];
const QUIT_SOUNDS2: [i32; 8] = [80, 93, 95, 31, 56, 72, 78, 52];

// dstrings.h message strings.
const PRESSYN: &str = "press y or n.";
const MSG_NEWGAME: &str = "you can't start a new game\nwhile in a network game.\n\npress a key.";
const MSG_NIGHTMARE: &str =
    "are you sure? this skill level\nisn't even remotely fair.\n\npress y or n.";
const MSG_SWSTRING: &str = "this is the shareware version of doom.\n\nyou need to order the entire trilogy.\n\npress a key.";
const MSG_LOADNET: &str = "you can't do load while in a net game!\n\npress a key.";
const MSG_QLOADNET: &str = "you can't quickload during a netgame!\n\npress a key.";
const MSG_QSAVESPOT: &str = "you haven't picked a quicksave slot yet!\n\npress a key.";
const MSG_SAVEDDEAD: &str = "you can't save if you aren't playing!\n\npress a key.";
const MSG_MSGOFF: &str = "Messages OFF";
const MSG_MSGON: &str = "Messages ON";
const MSG_NETEND: &str = "you can't end a netgame!\n\npress a key.";
const MSG_ENDGAME: &str = "are you sure you want to end the game?\n\npress y or n.";
const DOSY: &str = "(press y to quit to dos.)";
const DETAILHI: &str = "High detail";
const DETAILLO: &str = "Low detail";
const GAMMALVL: [&str; 5] = [
    "Gamma correction OFF",
    "Gamma correction level 1",
    "Gamma correction level 2",
    "Gamma correction level 3",
    "Gamma correction level 4",
];
const EMPTYSTRING: &str = "empty slot";

// dstrings.c's end messages.
const DOOM1_ENDMSG: [&str; 8] = [
    "are you sure you want to\nquit this great game?",
    "please don't leave, there's more\ndemons to toast!",
    "let's beat it -- this is turning\ninto a bloodbath!",
    "i wouldn't leave if i were you.\ndos is much worse.",
    "you're trying to say you like dos\nbetter than me, right?",
    "don't leave yet -- there's a\ndemon around that corner!",
    "ya know, next time you come in here\ni'm gonna toast ya.",
    "go ahead and leave. see if i care.",
];
const DOOM2_ENDMSG: [&str; 8] = [
    "are you sure you want to\nquit this great game?",
    "you want to quit?\nthen, thou hast lost an eighth!",
    "don't go now, there's a \ndimensional shambler waiting\nat the dos prompt!",
    "get outta here and go back\nto your boring programs.",
    "if i were your boss, i'd \n deathmatch ya in a minute!",
    "look, bud. you leave now\nand you forfeit your body count!",
    "just leave. when you come\nback, i'll be waiting with a bat.",
    "you're lucky i don't smack\nyou for thinking about leaving.",
];

/// m_menu.c's menu ids — the index into `Engine::menu_defs`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuId {
    Main,
    Epi,
    New,
    Options,
    Read1,
    Read2,
    Sound,
    Load,
    Save,
}

const NUM_MENUS: usize = 9;

impl MenuId {
    pub const fn idx(self) -> usize {
        self as usize
    }
}

/// The item routines (the C's `void (*)(int)` function pointers).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuRoutine {
    NewGame,
    Episode,
    ChooseSkill,
    Options,
    EndGame,
    ChangeMessages,
    ChangeDetail,
    SizeDisplay,
    ChangeSensitivity,
    Sound,
    SfxVol,
    MusicVol,
    ReadThis,
    ReadThis2,
    FinishReadThis,
    QuitDOOM,
    LoadSelect,
    SaveSelect,
}

/// The menu drawers (the C's `void (*)(void)` routine pointers).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DrawFn {
    MainMenu,
    NewGame,
    Episode,
    Options,
    ReadThis1,
    ReadThis2,
    Sound,
    Load,
    Save,
}

/// The message routines (the C's `void (*)(int)` messageRoutine).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MsgRoutine {
    EndGameResponse,
    QuitResponse,
    QuickSaveResponse,
    QuickLoadResponse,
    VerifyNightmare,
}

#[derive(Clone)]
pub struct MenuItem {
    pub status: i16,
    pub name: String,
    pub routine: Option<MenuRoutine>,
    pub alpha: u8,
}

#[derive(Clone)]
pub struct MenuDef {
    pub numitems: i16,
    pub prev: Option<MenuId>,
    pub items: Vec<MenuItem>,
    pub draw: DrawFn,
    pub x: i16,
    pub y: i16,
    pub last_on: i16,
}

fn item(status: i16, name: &str, routine: Option<MenuRoutine>, alpha: u8) -> MenuItem {
    MenuItem {
        status,
        name: name.to_string(),
        routine,
        alpha,
    }
}

/// The C's static tables, built fresh by `M_Init` (which mutates them).
fn build_menu_defs() -> Vec<MenuDef> {
    let main_items = vec![
        item(1, "M_NGAME", Some(MenuRoutine::NewGame), b'n'),
        item(1, "M_OPTION", Some(MenuRoutine::Options), b'o'),
        item(1, "M_LOADG", Some(MenuRoutine::LoadSelect), b'l'),
        item(1, "M_SAVEG", Some(MenuRoutine::SaveSelect), b's'),
        item(1, "M_RDTHIS", Some(MenuRoutine::ReadThis), b'r'),
        item(1, "M_QUITG", Some(MenuRoutine::QuitDOOM), b'q'),
    ];
    let epi_items = vec![
        item(1, "M_EPI1", Some(MenuRoutine::Episode), b'k'),
        item(1, "M_EPI2", Some(MenuRoutine::Episode), b't'),
        item(1, "M_EPI3", Some(MenuRoutine::Episode), b'i'),
        item(1, "M_EPI4", Some(MenuRoutine::Episode), b't'),
    ];
    let new_items = vec![
        item(1, "M_JKILL", Some(MenuRoutine::ChooseSkill), b'i'),
        item(1, "M_ROUGH", Some(MenuRoutine::ChooseSkill), b'h'),
        item(1, "M_HURT", Some(MenuRoutine::ChooseSkill), b'h'),
        item(1, "M_ULTRA", Some(MenuRoutine::ChooseSkill), b'u'),
        item(1, "M_NMARE", Some(MenuRoutine::ChooseSkill), b'n'),
    ];
    let options_items = vec![
        item(1, "M_ENDGAM", Some(MenuRoutine::EndGame), b'e'),
        item(1, "M_MESSG", Some(MenuRoutine::ChangeMessages), b'm'),
        item(1, "M_DETAIL", Some(MenuRoutine::ChangeDetail), b'g'),
        item(2, "M_SCRNSZ", Some(MenuRoutine::SizeDisplay), b's'),
        item(-1, "", None, 0),
        item(2, "M_MSENS", Some(MenuRoutine::ChangeSensitivity), b'm'),
        item(-1, "", None, 0),
        item(1, "M_SVOL", Some(MenuRoutine::Sound), b's'),
    ];
    let read1_items = vec![item(1, "", Some(MenuRoutine::ReadThis2), 0)];
    let read2_items = vec![item(1, "", Some(MenuRoutine::FinishReadThis), 0)];
    let sound_items = vec![
        item(2, "M_SFXVOL", Some(MenuRoutine::SfxVol), b's'),
        item(-1, "", None, 0),
        item(2, "M_MUSVOL", Some(MenuRoutine::MusicVol), b'm'),
        item(-1, "", None, 0),
    ];
    let mut load_items = Vec::new();
    for ch in b'1'..=b'6' {
        load_items.push(item(1, "", Some(MenuRoutine::LoadSelect), ch));
    }
    let save_items = load_items.clone();

    vec![
        MenuDef {
            numitems: 6,
            prev: None,
            items: main_items,
            draw: DrawFn::MainMenu,
            x: 97,
            y: 64,
            last_on: 0,
        },
        MenuDef {
            numitems: 4,
            prev: Some(MenuId::Main),
            items: epi_items,
            draw: DrawFn::Episode,
            x: 48,
            y: 63,
            last_on: 0,
        },
        MenuDef {
            numitems: 5,
            prev: Some(MenuId::Epi),
            items: new_items,
            draw: DrawFn::NewGame,
            x: 48,
            y: 63,
            last_on: 2,
        },
        MenuDef {
            numitems: 8,
            prev: Some(MenuId::Main),
            items: options_items,
            draw: DrawFn::Options,
            x: 60,
            y: 37,
            last_on: 0,
        },
        MenuDef {
            numitems: 1,
            prev: Some(MenuId::Main),
            items: read1_items,
            draw: DrawFn::ReadThis1,
            x: 280,
            y: 185,
            last_on: 0,
        },
        MenuDef {
            numitems: 1,
            prev: Some(MenuId::Read1),
            items: read2_items,
            draw: DrawFn::ReadThis2,
            x: 330,
            y: 175,
            last_on: 0,
        },
        MenuDef {
            numitems: 4,
            prev: Some(MenuId::Options),
            items: sound_items,
            draw: DrawFn::Sound,
            x: 80,
            y: 64,
            last_on: 0,
        },
        MenuDef {
            numitems: 6,
            prev: Some(MenuId::Main),
            items: load_items,
            draw: DrawFn::Load,
            x: 80,
            y: 54,
            last_on: 0,
        },
        MenuDef {
            numitems: 6,
            prev: Some(MenuId::Main),
            items: save_items,
            draw: DrawFn::Save,
            x: 80,
            y: 54,
            last_on: 0,
        },
    ]
}

impl Engine {
    /// `M_Init` (m_menu.c): reset the menu state and apply the
    /// commercial/episode table mutations.
    pub fn m_init(&mut self) {
        self.menu_defs = build_menu_defs();
        self.menuactive = false;
        self.current_menu = MenuId::Main;
        self.item_on = self.menu_defs[MenuId::Main.idx()].last_on;
        self.which_skull = 0;
        self.skull_anim_counter = 10;
        self.screen_size = self.screenblocks - 3;
        self.message_to_print = 0;
        self.message_string = None;
        self.message_last_menu_active = false;
        self.quick_save_slot = -1;

        if self.gamemode == crate::stubs::MODE_COMMERCIAL {
            // MainMenu[readthis] = MainMenu[quitdoom]
            self.menu_defs[MenuId::Main.idx()].items[4].name = "M_QUITG".to_string();
            self.menu_defs[MenuId::Main.idx()].numitems -= 1;
            self.menu_defs[MenuId::Main.idx()].y += 8;
            self.menu_defs[MenuId::New.idx()].prev = Some(MenuId::Main);
        }
        if self.gameversion < crate::stubs::EXE_ULTIMATE {
            self.menu_defs[MenuId::Epi.idx()].numitems -= 1;
        }
    }

    /// `M_Ticker` (m_menu.c): the skull animation counter runs every tic
    /// (no `menuactive` guard in the C).
    pub fn m_ticker(&mut self) {
        self.skull_anim_counter -= 1;
        if self.skull_anim_counter <= 0 {
            self.which_skull ^= 1;
            self.skull_anim_counter = 8;
        }
    }

    /// `M_Responder` (m_menu.c). Keyboard-only in practice; the joystick
    /// and mouse branches are implemented for faithfulness.
    pub fn m_responder(&mut self, ev: &Event, plat: &mut dyn Platform) -> bool {
        if self.testcontrols {
            if ev.typ == EV_QUIT
                || (ev.typ == EV_KEYDOWN
                    && (ev.data1 == KEY_MENU_ACTIVATE || ev.data1 == KEY_MENU_QUIT))
            {
                self.i_quit();
                return true;
            }
            return false;
        }

        if ev.typ == EV_QUIT {
            if self.menuactive
                && self.message_to_print != 0
                && self.message_routine == Some(MsgRoutine::QuitResponse)
            {
                self.m_quit_response(KEY_MENU_CONFIRM, plat);
            } else {
                self.s_start_sound(None, SFX_SWATCHN, plat);
                self.m_quit_doom(0, plat);
            }
            return true;
        }

        let mut ch: i32 = 0;
        let mut key: i32 = -1;

        if ev.typ == EV_JOYSTICK && self.joywait < self.i_get_time(plat) {
            if ev.data3 < 0 {
                key = KEY_MENU_UP;
                self.joywait = self.i_get_time(plat) + 5;
            } else if ev.data3 > 0 {
                key = KEY_MENU_DOWN;
                self.joywait = self.i_get_time(plat) + 5;
            }
            if ev.data2 < 0 {
                key = KEY_MENU_LEFT;
                self.joywait = self.i_get_time(plat) + 2;
            } else if ev.data2 > 0 {
                key = KEY_MENU_RIGHT;
                self.joywait = self.i_get_time(plat) + 2;
            }
            if ev.data1 & 1 != 0 {
                key = KEY_MENU_FORWARD;
                self.joywait = self.i_get_time(plat) + 5;
            }
            if ev.data1 & 2 != 0 {
                key = KEY_MENU_BACK;
                self.joywait = self.i_get_time(plat) + 5;
            }
            if self.joybmenu >= 0 && (ev.data1 & (1 << self.joybmenu)) != 0 {
                key = KEY_MENU_ACTIVATE;
                self.joywait = self.i_get_time(plat) + 5;
            }
        } else if ev.typ == EV_MOUSE && self.mousewait < self.i_get_time(plat) {
            self.menu_mousey += ev.data3;
            if self.menu_mousey < self.menu_lasty - 30 {
                key = KEY_MENU_DOWN;
                self.mousewait = self.i_get_time(plat) + 5;
                self.menu_lasty -= 30;
                self.menu_mousey = self.menu_lasty;
            } else if self.menu_mousey > self.menu_lasty + 30 {
                key = KEY_MENU_UP;
                self.mousewait = self.i_get_time(plat) + 5;
                self.menu_lasty += 30;
                self.menu_mousey = self.menu_lasty;
            }
            self.menu_mousex += ev.data2;
            if self.menu_mousex < self.menu_lastx - 30 {
                key = KEY_MENU_LEFT;
                self.mousewait = self.i_get_time(plat) + 5;
                self.menu_lastx -= 30;
                self.menu_mousex = self.menu_lastx;
            } else if self.menu_mousex > self.menu_lastx + 30 {
                key = KEY_MENU_RIGHT;
                self.mousewait = self.i_get_time(plat) + 5;
                self.menu_lastx += 30;
                self.menu_mousex = self.menu_lastx;
            }
            if ev.data1 & 1 != 0 {
                key = KEY_MENU_FORWARD;
                self.mousewait = self.i_get_time(plat) + 15;
            }
            if ev.data1 & 2 != 0 {
                key = KEY_MENU_BACK;
                self.mousewait = self.i_get_time(plat) + 15;
            }
        } else if ev.typ == EV_KEYDOWN {
            key = ev.data1;
            ch = ev.data2;
        }

        if key == -1 {
            return false;
        }

        // Save Game string input.
        if self.save_string_enter {
            match key {
                0x7F => {
                    // KEY_BACKSPACE
                    if self.save_char_index > 0 {
                        self.save_char_index -= 1;
                        let s = &mut self.savegame_strings[self.save_slot as usize];
                        s[self.save_char_index as usize] = 0;
                    }
                }
                KEY_MENU_ACTIVATE => {
                    self.save_string_enter = false;
                    let old = self.save_old_string;
                    self.savegame_strings[self.save_slot as usize] = old;
                }
                KEY_MENU_FORWARD => {
                    self.save_string_enter = false;
                    if self.savegame_strings[self.save_slot as usize][0] != 0 {
                        self.m_do_save(self.save_slot, plat);
                    }
                }
                _ => {
                    let mut c = ch;
                    if self.vanilla_keyboard_mapping {
                        c = key;
                    }
                    if c >= b'a' as i32 && c <= b'z' as i32 {
                        c -= 32;
                    }
                    let idx = c.wrapping_sub(HU_FONTSTART as i32);
                    if c != b' ' as i32 && (idx < 0 || idx >= HU_FONTSIZE as i32) {
                        // break
                    } else if c >= 32
                        && c <= 127
                        && (self.save_char_index as usize) < SAVESTRINGSIZE - 1
                        && (self.m_string_width(
                            &Self::savegame_string(self, self.save_slot as usize),
                        ) < (SAVESTRINGSIZE as i32 - 2) * 8)
                    {
                        let s = &mut self.savegame_strings[self.save_slot as usize];
                        s[self.save_char_index as usize] = c as u8;
                        self.save_char_index += 1;
                        s[self.save_char_index as usize] = 0;
                    }
                }
            }
            return true;
        }

        // Messages that need input.
        if self.message_to_print != 0 {
            if self.message_needs_input
                && key != b' ' as i32
                && key != KEY_MENU_ACTIVATE
                && key != KEY_MENU_CONFIRM
                && key != KEY_MENU_ABORT
            {
                return false;
            }
            self.menuactive = self.message_last_menu_active;
            self.message_to_print = 0;
            if let Some(r) = self.message_routine {
                self.m_message_routine(key, r, plat);
            }
            self.menuactive = false;
            self.s_start_sound(None, SFX_SWATCHX, plat);
            return true;
        }

        if (self.devparm && key == KEY_MENU_HELP) || (key != 0 && key == KEY_MENU_SCREENSHOT) {
            self.g_screen_shot();
            return true;
        }

        // F-keys, menu inactive.
        if !self.menuactive {
            if key == KEY_MENU_DECScreen {
                if self.automapactive || self.hu.chat_on {
                    return false;
                }
                self.m_size_display(0, plat);
                self.s_start_sound(None, SFX_STNMOV, plat);
                return true;
            } else if key == KEY_MENU_INSCREEN {
                if self.automapactive || self.hu.chat_on {
                    return false;
                }
                self.m_size_display(1, plat);
                self.s_start_sound(None, SFX_STNMOV, plat);
                return true;
            } else if key == KEY_MENU_HELP {
                self.m_start_control_panel();
                self.current_menu = if self.gamemode == crate::stubs::MODE_RETAIL {
                    MenuId::Read2
                } else {
                    MenuId::Read1
                };
                self.item_on = 0;
                self.s_start_sound(None, SFX_SWATCHN, plat);
                return true;
            } else if key == KEY_MENU_SAVE {
                self.m_start_control_panel();
                self.s_start_sound(None, SFX_SWATCHN, plat);
                self.m_save_game(0, plat);
                return true;
            } else if key == KEY_MENU_LOAD {
                self.m_start_control_panel();
                self.s_start_sound(None, SFX_SWATCHN, plat);
                self.m_load_game(0, plat);
                return true;
            } else if key == KEY_MENU_VOLUME {
                self.m_start_control_panel();
                self.current_menu = MenuId::Sound;
                self.item_on = 0; // sfx_vol enum
                self.s_start_sound(None, SFX_SWATCHN, plat);
                return true;
            } else if key == KEY_MENU_DETAIL {
                self.m_change_detail(0, plat);
                self.s_start_sound(None, SFX_SWATCHN, plat);
                return true;
            } else if key == KEY_MENU_QSAVE {
                self.s_start_sound(None, SFX_SWATCHN, plat);
                self.m_quick_save(plat);
                return true;
            } else if key == KEY_MENU_ENDGAME {
                self.s_start_sound(None, SFX_SWATCHN, plat);
                self.m_end_game(0, plat);
                return true;
            } else if key == KEY_MENU_MESSAGES {
                self.m_change_messages(0);
                self.s_start_sound(None, SFX_SWATCHN, plat);
                return true;
            } else if key == KEY_MENU_QLOAD {
                self.s_start_sound(None, SFX_SWATCHN, plat);
                self.m_quick_load(plat);
                return true;
            } else if key == KEY_MENU_QUIT {
                self.s_start_sound(None, SFX_SWATCHN, plat);
                self.m_quit_doom(0, plat);
                return true;
            } else if key == KEY_MENU_GAMMA {
                self.use_gamma += 1;
                if self.use_gamma > 4 {
                    self.use_gamma = 0;
                }
                self.players[self.consoleplayer as usize].message =
                    Some(GAMMALVL[self.use_gamma as usize].to_string());
                self.i_set_palette(plat);
                return true;
            }
        }

        // Pop-up menu?
        if !self.menuactive {
            if key == KEY_MENU_ACTIVATE {
                self.m_start_control_panel();
                self.s_start_sound(None, SFX_SWATCHN, plat);
                return true;
            }
            return false;
        }

        // Keys usable within the menu.
        if key == KEY_MENU_DOWN {
            loop {
                if self.item_on + 1 > self.menu_defs[self.current_menu.idx()].numitems - 1 {
                    self.item_on = 0;
                } else {
                    self.item_on += 1;
                }
                self.s_start_sound(None, SFX_PSTOP, plat);
                if self.menu_defs[self.current_menu.idx()]
                    .items[self.item_on as usize]
                    .status
                    != -1
                {
                    break;
                }
            }
            return true;
        } else if key == KEY_MENU_UP {
            loop {
                if self.item_on == 0 {
                    self.item_on = self.menu_defs[self.current_menu.idx()].numitems - 1;
                } else {
                    self.item_on -= 1;
                }
                self.s_start_sound(None, SFX_PSTOP, plat);
                if self.menu_defs[self.current_menu.idx()]
                    .items[self.item_on as usize]
                    .status
                    != -1
                {
                    break;
                }
            }
            return true;
        } else if key == KEY_MENU_LEFT {
            let it = self.menu_defs[self.current_menu.idx()].items[self.item_on as usize].clone();
            if it.routine.is_some() && it.status == 2 {
                self.s_start_sound(None, SFX_STNMOV, plat);
                self.m_menu_routine(0, it.routine.unwrap(), plat);
            }
            return true;
        } else if key == KEY_MENU_RIGHT {
            let it = self.menu_defs[self.current_menu.idx()].items[self.item_on as usize].clone();
            if it.routine.is_some() && it.status == 2 {
                self.s_start_sound(None, SFX_STNMOV, plat);
                self.m_menu_routine(1, it.routine.unwrap(), plat);
            }
            return true;
        } else if key == KEY_MENU_FORWARD {
            let it = self.menu_defs[self.current_menu.idx()].items[self.item_on as usize].clone();
            if it.routine.is_some() && it.status != 0 {
                self.menu_defs[self.current_menu.idx()].last_on = self.item_on;
                if it.status == 2 {
                    self.m_menu_routine(1, it.routine.unwrap(), plat);
                    self.s_start_sound(None, SFX_STNMOV, plat);
                } else {
                    self.m_menu_routine(self.item_on as i32, it.routine.unwrap(), plat);
                    self.s_start_sound(None, SFX_PISTOL, plat);
                }
            }
            return true;
        } else if key == KEY_MENU_ACTIVATE {
            self.menu_defs[self.current_menu.idx()].last_on = self.item_on;
            self.m_clear_menus();
            self.s_start_sound(None, SFX_SWATCHX, plat);
            return true;
        } else if key == KEY_MENU_BACK {
            self.menu_defs[self.current_menu.idx()].last_on = self.item_on;
            if let Some(prev) = self.menu_defs[self.current_menu.idx()].prev {
                self.current_menu = prev;
                self.item_on = self.menu_defs[prev.idx()].last_on;
                self.s_start_sound(None, SFX_SWATCHN, plat);
            }
            return true;
        }

        // Shortcut keys.
        if ch != 0 || Self::is_null_key(key) {
            let numitems = self.menu_defs[self.current_menu.idx()].numitems as i32;
            let mut i = self.item_on as i32 + 1;
            loop {
                if i >= numitems {
                    i = 0;
                }
                if self.menu_defs[self.current_menu.idx()].items[i as usize].alpha == ch as u8 {
                    self.item_on = i as i16;
                    self.s_start_sound(None, SFX_PSTOP, plat);
                    return true;
                }
                if i == self.item_on as i32 {
                    break;
                }
                i += 1;
            }
        }
        false
    }

    fn is_null_key(key: i32) -> bool {
        key == KEY_PAUSE || key == KEY_CAPSLOCK || key == KEY_SCRLCK || key == KEY_NUMLOCK
    }

    fn savegame_string(&self, slot: usize) -> String {
        let bytes = &self.savegame_strings[slot];
        let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
        String::from_utf8_lossy(&bytes[..end]).into_owned()
    }

    /// Dispatch a message routine (the C's `messageRoutine(key)`).
    fn m_message_routine(&mut self, key: i32, r: MsgRoutine, plat: &mut dyn Platform) {
        match r {
            MsgRoutine::EndGameResponse => self.m_end_game_response(key, plat),
            MsgRoutine::QuitResponse => self.m_quit_response(key, plat),
            MsgRoutine::QuickSaveResponse => self.m_quick_save_response(key, plat),
            MsgRoutine::QuickLoadResponse => self.m_quick_load_response(key, plat),
            MsgRoutine::VerifyNightmare => self.m_verify_nightmare(key, plat),
        }
    }

    /// Dispatch an item routine (the C's `menuitems[i].routine(choice)`).
    fn m_menu_routine(&mut self, choice: i32, r: MenuRoutine, plat: &mut dyn Platform) {
        match r {
            MenuRoutine::NewGame => self.m_new_game(plat),
            MenuRoutine::Episode => self.m_episode(choice, plat),
            MenuRoutine::ChooseSkill => self.m_choose_skill(choice, plat),
            MenuRoutine::Options => self.m_setup_next_menu(MenuId::Options),
            MenuRoutine::EndGame => self.m_end_game(choice, plat),
            MenuRoutine::ChangeMessages => self.m_change_messages(choice),
            MenuRoutine::ChangeDetail => self.m_change_detail(choice, plat),
            MenuRoutine::SizeDisplay => self.m_size_display(choice, plat),
            MenuRoutine::ChangeSensitivity => self.m_change_sensitivity(choice),
            MenuRoutine::Sound => self.m_setup_next_menu(MenuId::Sound),
            MenuRoutine::SfxVol => self.m_sfx_vol(choice),
            MenuRoutine::MusicVol => self.m_music_vol(choice, plat),
            MenuRoutine::ReadThis => self.m_setup_next_menu(MenuId::Read1),
            MenuRoutine::ReadThis2 => self.m_read_this2(),
            MenuRoutine::FinishReadThis => self.m_finish_read_this(),
            MenuRoutine::QuitDOOM => self.m_quit_doom(choice, plat),
            MenuRoutine::LoadSelect => self.m_load_select(choice, plat),
            MenuRoutine::SaveSelect => self.m_save_select(choice),
        }
    }

    /// `M_StartControlPanel` (m_menu.c).
    pub fn m_start_control_panel(&mut self) {
        if self.menuactive {
            return;
        }
        self.menuactive = true;
        self.current_menu = MenuId::Main;
        self.item_on = self.menu_defs[MenuId::Main.idx()].last_on;
    }

    /// `M_ClearMenus`.
    pub fn m_clear_menus(&mut self) {
        self.menuactive = false;
    }

    /// `M_SetupNextMenu(def)`.
    pub fn m_setup_next_menu(&mut self, id: MenuId) {
        self.current_menu = id;
        self.item_on = self.menu_defs[id.idx()].last_on;
    }

    /// `M_Drawer` (m_menu.c).
    pub fn m_drawer(&mut self, plat: &mut dyn Platform) {
        self.inhelpscreens = false;
        if self.message_to_print != 0 {
            let msg = self.message_string.clone().unwrap_or_default();
            let height = self.m_string_height(&msg);
            let mut y = (crate::video::SCREENHEIGHT as i32) / 2 - height / 2;
            for line in msg.split('\n') {
                let w = self.m_string_width(line);
                let x = (crate::video::SCREENWIDTH as i32) / 2 - w / 2;
                self.m_write_text(x, y, line, plat);
                y += self.hu.fonts[0].height();
            }
            return;
        }
        if !self.menuactive {
            return;
        }
        let def = self.menu_defs[self.current_menu.idx()].clone();
        // currentMenu->routine()
        self.m_draw_fn(def.draw, plat);
        let mut x = def.x as i32;
        let mut y = def.y as i32;
        for i in 0..def.numitems as usize {
            let name = &def.items[i].name;
            if !name.is_empty() {
                self.v_draw_patch_direct(x, y, name, plat);
            }
            y += LINEHEIGHT;
        }
        let skull = if self.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        self.v_draw_patch_direct(
            def.x as i32 + SKULLXOFF,
            def.y as i32 - 5 + self.item_on as i32 * LINEHEIGHT,
            skull,
            plat,
        );
        let _ = x;
    }

    /// `V_DrawPatchDirect(x, y, name)`.
    fn v_draw_patch_direct(&mut self, x: i32, y: i32, name: &str, plat: &mut dyn Platform) {
        let lump = self
            .wads
            .cache_lump_name(name.as_bytes(), crate::w_wad::PU_CACHE);
        let data = self.wads.lump_data(lump).to_vec();
        self.video.draw_patch(x, y, &data);
        let _ = plat;
    }

    /// Dispatch a menu drawer.
    fn m_draw_fn(&mut self, f: DrawFn, plat: &mut dyn Platform) {
        match f {
            DrawFn::MainMenu => self.m_draw_main_menu(plat),
            DrawFn::NewGame => self.m_draw_new_game(plat),
            DrawFn::Episode => self.m_draw_episode(plat),
            DrawFn::Options => self.m_draw_options(plat),
            DrawFn::ReadThis1 => self.m_draw_read_this1(plat),
            DrawFn::ReadThis2 => self.m_draw_read_this2(plat),
            DrawFn::Sound => self.m_draw_sound(plat),
            DrawFn::Load => self.m_draw_load(plat),
            DrawFn::Save => self.m_draw_save(plat),
        }
    }

    fn m_draw_main_menu(&mut self, plat: &mut dyn Platform) {
        self.v_draw_patch_direct(94, 2, "M_DOOM", plat);
    }

    fn m_draw_new_game(&mut self, plat: &mut dyn Platform) {
        self.v_draw_patch_direct(96, 14, "M_NEWG", plat);
        self.v_draw_patch_direct(54, 38, "M_SKILL", plat);
    }

    fn m_draw_episode(&mut self, plat: &mut dyn Platform) {
        self.v_draw_patch_direct(54, 38, "M_EPISOD", plat);
    }

    fn m_draw_options(&mut self, plat: &mut dyn Platform) {
        let x = self.menu_defs[MenuId::Options.idx()].x as i32;
        let y = self.menu_defs[MenuId::Options.idx()].y as i32;
        self.v_draw_patch_direct(108, 15, "M_OPTTTL", plat);
        let detail = if self.detail_level == 0 { "M_GDHIGH" } else { "M_GDLOW" };
        self.v_draw_patch_direct(x + 175, y + 16 * 2, detail, plat);
        let msg = if self.show_messages { "M_MSGOFF" } else { "M_MSGON" };
        self.v_draw_patch_direct(x + 120, y + 16 * 1, msg, plat);
        self.m_draw_thermo(x, y + 16 * (5 + 1), 10, self.mouse_sensitivity, plat);
        self.m_draw_thermo(x, y + 16 * (3 + 1), 9, self.screen_size, plat);
    }

    fn m_draw_sound(&mut self, plat: &mut dyn Platform) {
        let x = self.menu_defs[MenuId::Sound.idx()].x as i32;
        let y = self.menu_defs[MenuId::Sound.idx()].y as i32;
        self.v_draw_patch_direct(60, 38, "M_SVOL", plat);
        self.m_draw_thermo(x, y + 16 * (0 + 1), 16, self.sfx_volume, plat);
        self.m_draw_thermo(x, y + 16 * (2 + 1), 16, self.music_volume, plat);
    }

    fn m_draw_load(&mut self, plat: &mut dyn Platform) {
        let x = self.menu_defs[MenuId::Load.idx()].x as i32;
        let y = self.menu_defs[MenuId::Load.idx()].y as i32;
        self.v_draw_patch_direct(72, 28, "M_LOADG", plat);
        for i in 0..LOAD_END {
            self.m_draw_save_load_border(x, y + 16 * i as i32, plat);
            let s = self.savegame_string(i);
            self.m_write_text(x, y + 16 * i as i32, &s, plat);
        }
    }

    fn m_draw_save(&mut self, plat: &mut dyn Platform) {
        let x = self.menu_defs[MenuId::Save.idx()].x as i32;
        let y = self.menu_defs[MenuId::Save.idx()].y as i32;
        self.v_draw_patch_direct(72, 28, "M_SAVEG", plat);
        for i in 0..LOAD_END {
            self.m_draw_save_load_border(x, y + 16 * i as i32, plat);
            let s = self.savegame_string(i);
            self.m_write_text(x, y + 16 * i as i32, &s, plat);
        }
        if self.save_string_enter {
            let s = self.savegame_string(self.save_slot as usize);
            let i = self.m_string_width(&s);
            self.m_write_text(x + i, y + 16 * self.save_slot, "_", plat);
        }
    }

    /// `M_DrawSaveLoadBorder(x, y)`.
    fn m_draw_save_load_border(&mut self, x: i32, y: i32, plat: &mut dyn Platform) {
        self.v_draw_patch_direct(x - 8, y + 7, "M_LSLEFT", plat);
        let mut x = x;
        for _ in 0..24 {
            self.v_draw_patch_direct(x, y + 7, "M_LSCNTR", plat);
            x += 8;
        }
        self.v_draw_patch_direct(x, y + 7, "M_LSRGHT", plat);
    }

    /// `M_DrawThermo(x, y, w, dot)`.
    fn m_draw_thermo(&mut self, x: i32, y: i32, w: i32, dot: i32, plat: &mut dyn Platform) {
        self.v_draw_patch_direct(x, y, "M_THERML", plat);
        for i in 0..w {
            self.v_draw_patch_direct(x + 8 + i * 8, y, "M_THERMM", plat);
        }
        self.v_draw_patch_direct(x + 8 + w * 8, y, "M_THERMR", plat);
        self.v_draw_patch_direct(x + 8 + dot * 8, y, "M_THERMO", plat);
    }

    fn m_draw_read_this1(&mut self, plat: &mut dyn Platform) {
        self.inhelpscreens = true;
        let mut lumpname = "CREDIT";
        let mut skullx = 330;
        let mut skully = 175;
        match self.gameversion {
            v if v == crate::stubs::EXE_DOOM_1_666
                || v == crate::stubs::EXE_DOOM_1_7
                || v == crate::stubs::EXE_DOOM_1_9
                || v == crate::stubs::EXE_HACX =>
            {
                if self.gamemode == crate::stubs::MODE_COMMERCIAL {
                    lumpname = "HELP";
                    skullx = 330;
                    skully = 165;
                } else {
                    lumpname = "HELP2";
                    skullx = 280;
                    skully = 185;
                }
            }
            v if v == crate::stubs::EXE_ULTIMATE || v == crate::stubs::EXE_CHEX => {
                lumpname = "HELP1";
            }
            v if v == crate::stubs::EXE_FINAL || v == crate::stubs::EXE_FINAL2 => {
                lumpname = "HELP";
            }
            _ => self.i_error("Unhandled game version"),
        }
        self.v_draw_patch_direct(0, 0, lumpname, plat);
        self.menu_defs[MenuId::Read1.idx()].x = skullx as i16;
        self.menu_defs[MenuId::Read1.idx()].y = skully as i16;
    }

    fn m_draw_read_this2(&mut self, plat: &mut dyn Platform) {
        self.inhelpscreens = true;
        self.v_draw_patch_direct(0, 0, "HELP1", plat);
    }

    /// `M_StringWidth` (m_menu.c).
    pub fn m_string_width(&self, s: &str) -> i32 {
        let mut w = 0;
        for &c in s.as_bytes() {
            let cu = if c >= b'a' && c <= b'z' { c - 32 } else { c };
            let idx = (cu as i32).wrapping_sub(HU_FONTSTART as i32);
            if idx < 0 || idx >= HU_FONTSIZE as i32 {
                w += 4;
            } else {
                w += self.hu.fonts[idx as usize].width();
            }
        }
        w
    }

    /// `M_StringHeight` (m_menu.c).
    pub fn m_string_height(&self, s: &str) -> i32 {
        let height = self.hu.fonts[0].height();
        let mut h = height;
        for &c in s.as_bytes() {
            if c == b'\n' {
                h += height;
            }
        }
        h
    }

    /// `M_WriteText(x, y, string)` (m_menu.c).
    pub fn m_write_text(&mut self, x: i32, y: i32, s: &str, plat: &mut dyn Platform) {
        let mut cx = x;
        let mut cy = y;
        for &c in s.as_bytes() {
            if c == b'\n' {
                cx = x;
                cy += 12;
                continue;
            }
            let cu = if c >= b'a' && c <= b'z' { c - 32 } else { c };
            let idx = (cu as i32).wrapping_sub(HU_FONTSTART as i32);
            if idx < 0 || idx >= HU_FONTSIZE as i32 {
                cx += 4;
                continue;
            }
            let glyph = &self.hu.fonts[idx as usize];
            let w = glyph.width();
            if cx + w > crate::video::SCREENWIDTH as i32 {
                break;
            }
            self.video.draw_patch(cx, cy, glyph);
            cx += w;
        }
        let _ = plat;
    }

    /// `M_StartMessage(string, routine, input)` (m_menu.c).
    pub fn m_start_message(&mut self, s: &str, routine: Option<MsgRoutine>, input: bool) {
        self.message_last_menu_active = self.menuactive;
        self.message_to_print = 1;
        self.message_string = Some(s.to_string());
        self.message_routine = routine;
        self.message_needs_input = input;
        self.menuactive = true;
    }

    /// `M_StopMessage` (m_menu.c).
    pub fn m_stop_message(&mut self) {
        self.menuactive = self.message_last_menu_active;
        self.message_to_print = 0;
    }

    // ---- routines ----

    fn m_new_game(&mut self, plat: &mut dyn Platform) {
        if self.netgame && !self.demoplayback {
            self.m_start_message(MSG_NEWGAME, None, false);
            return;
        }
        if self.gamemode == crate::stubs::MODE_COMMERCIAL
            || self.gameversion == crate::stubs::EXE_CHEX
        {
            self.m_setup_next_menu(MenuId::New);
        } else {
            self.m_setup_next_menu(MenuId::Epi);
        }
        let _ = plat;
    }

    fn m_episode(&mut self, choice: i32, plat: &mut dyn Platform) {
        if self.gamemode == crate::stubs::MODE_SHAREWARE && choice != 0 {
            self.m_start_message(MSG_SWSTRING, None, false);
            self.m_setup_next_menu(MenuId::Read1);
            return;
        }
        let mut choice = choice;
        if self.gamemode == crate::stubs::MODE_REGISTERED && choice > 2 {
            eprintln!("M_Episode: 4th episode requires UltimateDOOM\n");
            choice = 0;
        }
        self.epi = choice;
        self.m_setup_next_menu(MenuId::New);
        let _ = plat;
    }

    fn m_choose_skill(&mut self, choice: i32, plat: &mut dyn Platform) {
        if choice == 4 {
            // nightmare
            self.m_start_message(MSG_NIGHTMARE, Some(MsgRoutine::VerifyNightmare), true);
        } else {
            self.g_deferred_init_new(choice, self.epi + 1, 1);
            self.m_clear_menus();
        }
        let _ = plat;
    }

    fn m_verify_nightmare(&mut self, key: i32, plat: &mut dyn Platform) {
        if key != KEY_MENU_CONFIRM {
            return;
        }
        self.g_deferred_init_new(4, self.epi + 1, 1);
        self.m_clear_menus();
        let _ = plat;
    }

    fn m_end_game(&mut self, _choice: i32, plat: &mut dyn Platform) {
        if !self.usergame {
            self.s_start_sound(None, SFX_OOF, plat);
            return;
        }
        if self.netgame {
            self.m_start_message(MSG_NETEND, None, false);
        } else {
            self.m_start_message(MSG_ENDGAME, Some(MsgRoutine::EndGameResponse), true);
        }
    }

    fn m_end_game_response(&mut self, key: i32, plat: &mut dyn Platform) {
        if key != KEY_MENU_CONFIRM {
            return;
        }
        self.menu_defs[self.current_menu.idx()].last_on = self.item_on;
        self.m_clear_menus();
        self.d_start_title();
        let _ = plat;
    }

    fn m_read_this2(&mut self) {
        if self.gameversion <= crate::stubs::EXE_DOOM_1_9
            && self.gamemode != crate::stubs::MODE_COMMERCIAL
        {
            self.m_setup_next_menu(MenuId::Read2);
        } else {
            self.m_finish_read_this();
        }
    }

    fn m_finish_read_this(&mut self) {
        self.m_setup_next_menu(MenuId::Main);
    }

    fn m_quit_doom(&mut self, _choice: i32, plat: &mut dyn Platform) {
        let endmsg = if self.gamemode == crate::stubs::MODE_COMMERCIAL {
            &DOOM2_ENDMSG
        } else {
            &DOOM1_ENDMSG
        };
        let idx = (self.gametic % 8) as usize;
        self.end_string = format!("{}\n\n{}", endmsg[idx], DOSY);
        self.m_start_message(&self.end_string.clone(), Some(MsgRoutine::QuitResponse), true);
        let _ = plat;
    }

    fn m_quit_response(&mut self, key: i32, plat: &mut dyn Platform) {
        if key != KEY_MENU_CONFIRM {
            return;
        }
        if !self.netgame {
            let s = if self.gamemode == crate::stubs::MODE_COMMERCIAL {
                QUIT_SOUNDS2[((self.gametic >> 2) & 7) as usize]
            } else {
                QUIT_SOUNDS[((self.gametic >> 2) & 7) as usize]
            };
            self.s_start_sound(None, s, plat);
            self.i_wait_vbl(105);
            self.i_quit();
        }
    }

    fn m_change_messages(&mut self, _choice: i32) {
        self.show_messages = !self.show_messages;
        self.players[self.consoleplayer as usize].message =
            Some(if self.show_messages { MSG_MSGON } else { MSG_MSGOFF }.to_string());
        self.hu.message_dontfuckwithme = true;
    }

    fn m_change_sensitivity(&mut self, choice: i32) {
        if choice == 0 {
            if self.mouse_sensitivity > 0 {
                self.mouse_sensitivity -= 1;
            }
        } else if self.mouse_sensitivity < 9 {
            self.mouse_sensitivity += 1;
        }
    }

    fn m_change_detail(&mut self, _choice: i32, plat: &mut dyn Platform) {
        self.detail_level = 1 - self.detail_level;
        self.r_set_view_size(self.screenblocks, self.detail_level);
        self.players[self.consoleplayer as usize].message =
            Some(if self.detail_level == 0 { DETAILHI } else { DETAILLO }.to_string());
        let _ = plat;
    }

    fn m_size_display(&mut self, choice: i32, plat: &mut dyn Platform) {
        if choice == 0 {
            if self.screen_size > 0 {
                self.screenblocks -= 1;
                self.screen_size -= 1;
            }
        } else if self.screen_size < 8 {
            self.screenblocks += 1;
            self.screen_size += 1;
        }
        self.r_set_view_size(self.screenblocks, self.detail_level);
        let _ = plat;
    }

    fn m_sfx_vol(&mut self, choice: i32) {
        if choice == 0 {
            if self.sfx_volume > 0 {
                self.sfx_volume -= 1;
            }
        } else if self.sfx_volume < 15 {
            self.sfx_volume += 1;
        }
        self.s_set_sfx_volume(self.sfx_volume * 8);
    }

    fn m_music_vol(&mut self, choice: i32, plat: &mut dyn Platform) {
        if choice == 0 {
            if self.music_volume > 0 {
                self.music_volume -= 1;
            }
        } else if self.music_volume < 15 {
            self.music_volume += 1;
        }
        self.s_set_music_volume(self.music_volume * 8, plat);
    }

    fn m_load_select(&mut self, choice: i32, plat: &mut dyn Platform) {
        let name = self.p_save_game_file(choice);
        self.g_load_game(&name);
        self.m_clear_menus();
        let _ = plat;
    }

    fn m_load_game(&mut self, _choice: i32, plat: &mut dyn Platform) {
        if self.netgame {
            self.m_start_message(MSG_LOADNET, None, false);
        } else {
            self.m_setup_next_menu(MenuId::Load);
            self.m_read_save_strings();
        }
        let _ = plat;
    }

    fn m_save_game(&mut self, _choice: i32, plat: &mut dyn Platform) {
        if !self.usergame {
            self.m_start_message(MSG_SAVEDDEAD, None, false);
            return;
        }
        if self.gamestate != GS_LEVEL {
            return;
        }
        self.m_setup_next_menu(MenuId::Save);
        self.m_read_save_strings();
        let _ = plat;
    }

    fn m_save_select(&mut self, choice: i32) {
        self.save_string_enter = true;
        self.save_slot = choice;
        self.save_old_string = self.savegame_strings[choice as usize];
        if self.savegame_string(choice as usize) == EMPTYSTRING {
            self.savegame_strings[choice as usize][0] = 0;
        }
        self.save_char_index = self.savegame_string(choice as usize).len() as i32;
    }

    fn m_do_save(&mut self, slot: i32, plat: &mut dyn Platform) {
        let desc = self.savegame_string(slot as usize);
        self.g_save_game(slot, &desc);
        self.m_clear_menus();
        if self.quick_save_slot == -2 {
            self.quick_save_slot = slot;
        }
        let _ = plat;
    }

    fn m_quick_save(&mut self, plat: &mut dyn Platform) {
        if !self.usergame {
            self.s_start_sound(None, SFX_OOF, plat);
            return;
        }
        if self.gamestate != GS_LEVEL {
            return;
        }
        if self.quick_save_slot < 0 {
            self.m_start_control_panel();
            self.m_read_save_strings();
            self.m_setup_next_menu(MenuId::Save);
            self.quick_save_slot = -2;
            return;
        }
        let name = self.savegame_string(self.quick_save_slot as usize);
        let tempstring =
            format!("quicksave over your game named\n\n'{}'?\n\n{}", name, PRESSYN);
        self.m_start_message(&tempstring, Some(MsgRoutine::QuickSaveResponse), true);
    }

    fn m_quick_save_response(&mut self, key: i32, plat: &mut dyn Platform) {
        if key != KEY_MENU_CONFIRM {
            return;
        }
        self.m_do_save(self.quick_save_slot, plat);
        self.s_start_sound(None, SFX_SWATCHX, plat);
    }

    fn m_quick_load(&mut self, plat: &mut dyn Platform) {
        if self.netgame {
            self.m_start_message(MSG_QLOADNET, None, false);
        } else if self.quick_save_slot < 0 {
            self.m_start_message(MSG_QSAVESPOT, None, false);
        } else {
            let name = self.savegame_string(self.quick_save_slot as usize);
            let tempstring =
                format!("do you want to quickload the game named\n\n'{}'?\n\n{}", name, PRESSYN);
            self.m_start_message(&tempstring, Some(MsgRoutine::QuickLoadResponse), true);
        }
    }

    fn m_quick_load_response(&mut self, key: i32, plat: &mut dyn Platform) {
        if key != KEY_MENU_CONFIRM {
            return;
        }
        self.m_load_select(self.quick_save_slot, plat);
        self.s_start_sound(None, SFX_SWATCHX, plat);
    }

    /// `M_ReadSaveStrings` (m_menu.c).
    pub fn m_read_save_strings(&mut self) {
        for i in 0..LOAD_END {
            let name = self.p_save_game_file(i as i32);
            match std::fs::read(&name) {
                Ok(data) => {
                    let mut buf = [0u8; SAVESTRINGSIZE];
                    let n = data.len().min(SAVESTRINGSIZE);
                    buf[..n].copy_from_slice(&data[..n]);
                    self.savegame_strings[i] = buf;
                    self.menu_defs[MenuId::Load.idx()].items[i].status = 1;
                }
                Err(_) => {
                    let mut buf = [0u8; SAVESTRINGSIZE];
                    buf[..EMPTYSTRING.len()].copy_from_slice(EMPTYSTRING.as_bytes());
                    self.savegame_strings[i] = buf;
                    self.menu_defs[MenuId::Load.idx()].items[i].status = 0;
                }
            }
        }
    }

    /// `P_SaveGameFile(slot)` (p_saveg.c).
    pub fn p_save_game_file(&self, slot: i32) -> String {
        format!("{}doomsav{}.dsg", self.savegamedir, slot)
    }

    /// `G_LoadGame(name)` (g_game.c).
    pub fn g_load_game(&mut self, name: &str) {
        self.savename = name.to_string();
        self.gameaction = GA_LOADGAME;
    }

    /// `G_SaveGame(slot, desc)` (g_game.c) — the level-play archive is out
    /// of scope; the observable state (slot, description, action) is set.
    pub fn g_save_game(&mut self, slot: i32, desc: &str) {
        self.savegameslot = slot;
        let mut sd = [0u8; 32];
        let n = desc.len().min(31);
        sd[..n].copy_from_slice(&desc.as_bytes()[..n]);
        self.savedescription = sd;
        self.gameaction = GA_SAVEGAME;
    }

    /// `G_DeferedInitNew(skill, episode, map)` (g_game.c).
    pub fn g_deferred_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GA_NEWGAME;
    }

    /// `G_ScreenShot` (g_game.c) — unreachable (devparm false, screenshot
    /// key 0).
    pub fn g_screen_shot(&mut self) {
        self.gameaction = GA_SCREENSHOT;
    }
}

// Patch glyph accessors (hu.rs stores raw STCFN patch bytes).
trait GlyphPatch {
    fn width(&self) -> i32;
    fn height(&self) -> i32;
}

impl GlyphPatch for Vec<u8> {
    fn width(&self) -> i32 {
        i16::from_le_bytes([self[0], self[1]]) as i32
    }
    fn height(&self) -> i32 {
        i16::from_le_bytes([self[2], self[3]]) as i32
    }
}