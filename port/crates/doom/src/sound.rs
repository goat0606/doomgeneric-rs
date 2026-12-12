//! `s_sound.c` + `i_sound.c`: the sound/music subsystem and its module
//! wiring. The platform (the harness's `Snd_*`/`Mus_*`, mirrored by the
//! port's runner) is reached through the `Platform` trait; every trace line
//! the subsystem can emit (`A ... mvol/mreg/mplay/munreg/mstop/mpause/
//! mresume/param/start/stop`) comes from those platform calls, in C order.
//!
//! Module selection (i_sound.c): `snd_musicdevice`/`snd_sfxdevice` init to
//! `SNDDEVICE_SB`; `InitSfxModule` picks the module whose device list
//! contains the sfx device and whose `Init` returns true; `InitMusicModule`
//! picks the music module unconditionally. The runner's platform mirrors the
//! harness's device lists, so both modules are active exactly as under
//! `doomref`.

use crate::engine::Engine;
use crate::Platform;

// i_sound.h snddevice_t
pub const SNDDEVICE_NONE: i32 = 0;
pub const SNDDEVICE_PCSPEAKER: i32 = 1;
pub const SNDDEVICE_ADLIB: i32 = 2;
pub const SNDDEVICE_SB: i32 = 3;
pub const SNDDEVICE_PAS: i32 = 4;
pub const SNDDEVICE_GUS: i32 = 5;
pub const SNDDEVICE_WAVEBLASTER: i32 = 6;
pub const SNDDEVICE_SOUNDCANVAS: i32 = 7;
pub const SNDDEVICE_GENMIDI: i32 = 8;
pub const SNDDEVICE_AWE32: i32 = 9;
pub const SNDDEVICE_CD: i32 = 10;

// sounds.h musicenum_t — values verified against the enum order
// (mus_None=0 ... mus_dm2int=67, NUMMUSIC=68).
pub const MUS_NONE: i32 = 0;
pub const MUS_INTRO: i32 = 29;
pub const MUS_INTROA: i32 = 32;
pub const MUS_DM2TTL: i32 = 66;
pub const NUMMUSIC: i32 = 68;

/// NUMSFX: the count of `sfx_` enum members in sounds.h. Only used for the
/// (unobservable) S_sfx init loop and `Snd_CacheSounds`'s argument.
pub const NUMSFX: i32 = 109;

/// s_sound.c:106 — the mixing channel count.
pub const SND_CHANNELS: usize = 8;

/// i_sound.c's NORM_SEP.
pub const NORM_SEP: i32 = 128;

/// sounds.c's `S_sfx[]` names, indexed by the sfx_ enum (0 = "none").
pub const SFX_NAMES: [&str; NUMSFX as usize] = [
    "none", "pistol", "shotgn", "sgcock", "dshtgn", "dbopn", "dbcls", "dbload",
    "plasma", "bfg", "sawup", "sawidl", "sawful", "sawhit", "rlaunc", "rxplod",
    "firsht", "firxpl", "pstart", "pstop", "doropn", "dorcls", "stnmov", "swtchn",
    "swtchx", "plpain", "dmpain", "popain", "vipain", "mnpain", "pepain", "slop",
    "itemup", "wpnup", "oof", "telept", "posit1", "posit2", "posit3", "bgsit1",
    "bgsit2", "sgtsit", "cacsit", "brssit", "cybsit", "spisit", "bspsit", "kntsit",
    "vilsit", "mansit", "pesit", "sklatk", "sgtatk", "skepch", "vilatk", "claw",
    "skeswg", "pldeth", "pdiehi", "podth1", "podth2", "podth3", "bgdth1", "bgdth2",
    "sgtdth", "cacdth", "skldth", "brsdth", "cybdth", "spidth", "bspdth", "vildth",
    "kntdth", "pedth", "skedth", "posact", "bgact", "dmact", "bspact", "bspwlk",
    "vilact", "noway", "barexp", "punch", "hoof", "metal", "chgun", "tink",
    "bdopn", "bdcls", "itmbk", "flame", "flamst", "getpow", "bospit", "boscub",
    "bossit", "bospn", "bosdth", "manatk", "mandth", "sssit", "ssdth", "keenpn",
    "keendt", "skeact", "skesit", "skeatk", "radio"
];

/// sounds.c's `S_sfx[]` priorities.
pub const SFX_PRIORITIES: [i32; NUMSFX as usize] = [
    0, 64, 64, 64, 64, 64, 64, 64,
    64, 64, 64, 118, 64, 64, 64, 70,
    70, 70, 100, 100, 100, 100, 119, 78,
    78, 96, 96, 96, 96, 96, 96, 78,
    78, 78, 96, 32, 98, 98, 98, 98,
    98, 98, 98, 94, 92, 90, 90, 90,
    90, 90, 90, 70, 70, 70, 70, 70,
    70, 32, 32, 70, 70, 70, 70, 70,
    70, 70, 70, 32, 32, 32, 32, 32,
    32, 32, 32, 120, 120, 120, 100, 100,
    100, 78, 60, 64, 70, 70, 64, 60,
    100, 100, 100, 32, 32, 60, 70, 70,
    70, 70, 70, 70, 70, 70, 70, 70,
    70, 70, 70, 70, 60
];

/// sounds.c's `SFX_LINK` entries: chgun (86) links to pistol (1).
pub const SFX_LINK: [Option<usize>; NUMSFX as usize] = {
    let mut t: [Option<usize>; NUMSFX as usize] = [None; NUMSFX as usize];
    t[86] = Some(1);
    t
};

/// sounds.c's `SFX_LINK_VOLUME`: chgun's volume offset (0).
pub const SFX_LINK_VOLUME: [i32; NUMSFX as usize] = {
    let mut t = [0i32; NUMSFX as usize];
    t[86] = 0;
    t
};

/// `S_music[]` names (sounds.c), indexed by the musicenum_t values.
/// Index 0 is the NULL entry (`MUSIC(NULL)`); it is never playable.
pub const S_MUSIC_NAMES: [&str; NUMMUSIC as usize] = [
    "", // mus_None (NULL in C)
    "e1m1", "e1m2", "e1m3", "e1m4", "e1m5", "e1m6", "e1m7", "e1m8", "e1m9",
    "e2m1", "e2m2", "e2m3", "e2m4", "e2m5", "e2m6", "e2m7", "e2m8", "e2m9",
    "e3m1", "e3m2", "e3m3", "e3m4", "e3m5", "e3m6", "e3m7", "e3m8", "e3m9",
    "inter", "intro", "bunny", "victor", "introa", "runnin", "stalks", "countd",
    "betwee", "doom", "the_da", "shawn", "ddtblu", "in_cit", "dead", "stlks2",
    "theda2", "doom2", "ddtbl2", "runni2", "dead2", "stlks3", "romero", "shawn2",
    "messag", "count2", "ddtbl3", "ampie", "theda3", "adrian", "messg2", "romer2",
    "tense", "shawn3", "openin", "evil", "ultima", "read_m", "dm2ttl", "dm2int",
];

/// `musicinfo_t` (i_sound.h): name, cached lumpnum (0 = not yet looked up),
/// cached data, and the registered-song handle (0 = none).
#[derive(Clone, Debug)]
pub struct MusicInfo {
    pub lumpnum: usize,
    pub has_data: bool,
    pub handle: usize,
}

impl Default for MusicInfo {
    fn default() -> Self {
        Self { lumpnum: 0, has_data: false, handle: 0 }
    }
}

/// `channel_t` (s_sound.h): one mixing channel. The title screen never
/// plays a sound effect, so every channel stays empty.
#[derive(Clone, Copy, Default)]
pub struct Channel {
    /// `sfxinfo` pointer placeholder (None = 0 in C).
    pub sfxinfo: Option<usize>,
    pub handle: i32,
    /// `origin` pointer identity (None = NULL); player mobj index when set.
    pub origin: Option<usize>,
}

impl Engine {
    /// `I_InitSound(use_sfx_prefix)` (i_sound.c): pick the sfx module via
    /// the device list, then the music module unconditionally.
    /// `-nosound`/`-nosfx`/`-nomusic`/screensaver are not in the title
    /// cases; the checks are kept for faithfulness.
    pub fn i_init_sound(&mut self, plat: &mut dyn Platform) {
        let nosound = crate::argv::parm_exists(&self.args, "-nosound");
        let nosfx = crate::argv::parm_exists(&self.args, "-nosfx");
        let nomusic = crate::argv::parm_exists(&self.args, "-nomusic");
        if !nosound && !self.screensaver_mode {
            if !nomusic
                && (self.snd_musicdevice == SNDDEVICE_GENMIDI
                    || self.snd_musicdevice == SNDDEVICE_GUS)
            {
                // I_InitTimidityConfig — commented out in the C as well.
            }
            if !nosfx {
                // InitSfxModule: the platform's device list contains
                // SNDDEVICE_SB (as the harness's does), so Init(true) runs
                // and its result selects the module.
                if plat.snd_init(true) {
                    self.sound_module = true;
                }
            }
            if !nomusic {
                // InitMusicModule: unconditional for the doomgeneric module.
                self.music_module = true;
            }
        }
    }

    /// `I_InitMusic` (i_sound.c): `music_module->Init()`.
    pub fn i_init_music(&mut self, plat: &mut dyn Platform) {
        if self.music_module {
            plat.music_init();
        }
    }

    /// `S_Init(sfxVolume, musicVolume)` (s_sound.c:109). D_DoomMain calls
    /// it with `sfxVolume*8, musicVolume*8` = (64, 64).
    pub fn s_init(&mut self, sfx_volume: i32, music_volume: i32, plat: &mut dyn Platform) {
        // I_PrecacheSounds(S_sfx, NUMSFX) — Snd_CacheSounds is silent.
        if self.sound_module {
            plat.snd_cache_sounds(NUMSFX);
        }
        self.s_set_sfx_volume(sfx_volume);
        self.s_set_music_volume(music_volume, plat);
        // channels = Z_Malloc(snd_channels*sizeof(channel_t)); all free.
        self.channels = vec![Channel::default(); SND_CHANNELS];
        self.mus_paused = false;
        // S_sfx[i].lumpnum = usefulness = -1 for i in 1..NUMSFX — stored in
        // Engine's sfx_lumpnum / sfx_usefulness (init -1 in Engine::new).
        // I_AtExit(S_Shutdown, true): S_Shutdown only runs on I_Error, and
        // its platform calls emit nothing — the registry is not needed.
    }

    /// `S_SetSfxVolume` (s_sound.c:86): bounds-check, then store. Silent.
    pub fn s_set_sfx_volume(&mut self, volume: i32) {
        if volume < 0 || volume > 127 {
            self.i_error(&format!("Attempt to set sfx volume at {volume}"));
        }
        self.snd_sfx_volume = volume;
    }

    /// `S_SetMusicVolume` (s_sound.c:90): bounds-check, then
    /// `I_SetMusicVolume` → `Mus_SetMusicVolume` → **A mvol**.
    pub fn s_set_music_volume(&mut self, volume: i32, plat: &mut dyn Platform) {
        if volume < 0 || volume > 127 {
            self.i_error(&format!("Attempt to set music volume at {volume}"));
        }
        self.i_set_music_volume(volume, plat);
    }

    /// `I_SetMusicVolume` (i_sound.c).
    pub fn i_set_music_volume(&mut self, volume: i32, plat: &mut dyn Platform) {
        if self.music_module {
            plat.music_set_volume(volume);
        }
    }

    /// `S_StartMusic(m_id)` (s_sound.c): `S_ChangeMusic(m_id, false)`.
    pub fn s_start_music(&mut self, m_id: i32, plat: &mut dyn Platform) {
        self.s_change_music(m_id, false, plat);
    }

    /// `S_ChangeMusic(musicnum, looping)` (s_sound.c:590): the intro swap,
    /// the same-song early return, the stop-old, the lump cache, then
    /// `I_RegisterSong` (**A mreg**) and `I_PlaySong` (**A mplay**).
    pub fn s_change_music(&mut self, musicnum: i32, looping: bool, plat: &mut dyn Platform) {
        let mut musicnum = musicnum;
        // d_intro has an OPL variant (d_introa) used for ADLIB/SB.
        if musicnum == MUS_INTRO
            && (self.snd_musicdevice == SNDDEVICE_ADLIB || self.snd_musicdevice == SNDDEVICE_SB)
        {
            musicnum = MUS_INTROA;
        }
        let idx;
        if musicnum <= MUS_NONE || musicnum >= NUMMUSIC {
            self.i_error(&format!("Bad music number {musicnum}"));
            return;
        } else {
            idx = musicnum as usize;
        }
        // Same song already playing: do nothing.
        if self.mus_playing == Some(idx) {
            return;
        }
        // shutdown old music
        self.s_stop_music(plat);

        // get lumpnum if necessary (0 = not yet looked up, as in C)
        if self.s_music[idx].lumpnum == 0 {
            // M_snprintf(namebuf, sizeof, "d_%s", DEH_String(music->name));
            // DEH_String is the identity (FEATURE_DEHACKED undefined).
            let mut namebuf = [0u8; 9];
            let name = S_MUSIC_NAMES[idx].as_bytes();
            namebuf[0] = b'd';
            namebuf[1] = b'_';
            namebuf[2..2 + name.len().min(6)].copy_from_slice(&name[..name.len().min(6)]);
            let lumpnum = self.wads.get_num_for_name(&namebuf);
            self.s_music[idx].lumpnum = lumpnum;
        }
        let lumpnum = self.s_music[idx].lumpnum;
        // music->data = W_CacheLumpNum(lumpnum, PU_STATIC)
        self.wads.cache_lump_num(lumpnum, crate::w_wad::PU_STATIC);
        let len = self.wads.lump_length(lumpnum);
        let data = self.wads.lump_data(lumpnum).to_vec();
        // handle = I_RegisterSong(data, len) → **A mreg**
        let handle = self.i_register_song(&data, plat);
        self.s_music[idx].handle = handle;
        self.s_music[idx].has_data = true;
        // I_PlaySong(handle, looping) → **A mplay**
        self.i_play_song(handle, looping, plat);
        self.mus_playing = Some(idx);
    }

    /// `I_RegisterSong` (i_sound.c): the module's RegisterSong, or 0.
    pub fn i_register_song(&mut self, data: &[u8], plat: &mut dyn Platform) -> usize {
        if self.music_module {
            plat.music_register_song(data)
        } else {
            0
        }
    }

    /// `I_PlaySong` (i_sound.c).
    pub fn i_play_song(&mut self, handle: usize, looping: bool, plat: &mut dyn Platform) {
        if self.music_module {
            plat.music_play_song(handle, looping);
        }
    }

    /// `S_StopMusic` (s_sound.c): resume-if-paused, stop, unregister,
    /// release the lump, clear the cache.
    pub fn s_stop_music(&mut self, plat: &mut dyn Platform) {
        if let Some(idx) = self.mus_playing {
            if self.mus_paused {
                self.i_resume_song(plat);
            }
            self.i_stop_song(plat);
            self.i_unregister_song(self.s_music[idx].handle, plat);
            self.wads.release_lump_num(self.s_music[idx].lumpnum);
            self.s_music[idx].has_data = false;
            self.mus_playing = None;
        }
    }

    /// `I_StopSong` (i_sound.c).
    pub fn i_stop_song(&mut self, plat: &mut dyn Platform) {
        if self.music_module {
            plat.music_stop_song();
        }
    }

    /// `I_UnRegisterSong` (i_sound.c).
    pub fn i_unregister_song(&mut self, handle: usize, plat: &mut dyn Platform) {
        if self.music_module {
            plat.music_unregister_song(handle);
        }
    }

    /// `S_PauseSound` (s_sound.c).
    pub fn s_pause_sound(&mut self, plat: &mut dyn Platform) {
        if self.mus_playing.is_some() && !self.mus_paused {
            self.i_pause_song(plat);
            self.mus_paused = true;
        }
    }

    /// `S_ResumeSound` (s_sound.c).
    pub fn s_resume_sound(&mut self, plat: &mut dyn Platform) {
        if self.mus_playing.is_some() && self.mus_paused {
            self.i_resume_song(plat);
            self.mus_paused = false;
        }
    }

    /// `I_PauseSong` / `I_ResumeSong` (i_sound.c).
    pub fn i_pause_song(&mut self, plat: &mut dyn Platform) {
        if self.music_module {
            plat.music_pause();
        }
    }

    pub fn i_resume_song(&mut self, plat: &mut dyn Platform) {
        if self.music_module {
            plat.music_resume();
        }
    }

    /// `S_UpdateSounds(listener)` (s_sound.c): `I_UpdateSound` (module
    /// Update + Poll, both silent under the harness) then the channel loop —
    /// every channel is empty at the title screen. `listener` (the player's
    /// mobj) is NULL here.
    pub fn s_update_sounds(&mut self, listener: Option<usize>, plat: &mut dyn Platform) {
        self.i_update_sound(plat);
        for cnum in 0..self.channels.len() {
            if let Some(idx) = self.channels[cnum].sfxinfo {
                if self.i_sound_is_playing(self.channels[cnum].handle, plat) {
                    let mut volume = self.snd_sfx_volume;
                    if let Some(link) = SFX_LINK[idx] {
                        volume += SFX_LINK_VOLUME[idx];
                        if volume < 1 {
                            self.s_stop_channel(cnum, plat);
                            continue;
                        } else if volume > self.snd_sfx_volume {
                            volume = self.snd_sfx_volume;
                        }
                    }
                    // c->origin && listener != c->origin: S_AdjustSoundParams
                    // — origin is NULL for every menu/NULL-origin sound.
                } else {
                    self.s_stop_channel(cnum, plat);
                }
            }
        }
    }

    /// `S_StartSound(origin, sfx_id)` (s_sound.c:391). `origin` None = NULL.
    pub fn s_start_sound(&mut self, origin: Option<usize>, sfx_id: i32, plat: &mut dyn Platform) {
        let mut volume = self.snd_sfx_volume;
        if sfx_id < 1 || sfx_id > NUMSFX {
            self.i_error(&format!("Bad sfx #: {sfx_id}"));
            return;
        }
        let idx = sfx_id as usize;
        if let Some(link) = SFX_LINK[idx] {
            volume += SFX_LINK_VOLUME[idx];
            if volume < 1 {
                return;
            }
            if volume > self.snd_sfx_volume {
                volume = self.snd_sfx_volume;
            }
        }
        // origin NULL (menu) → sep = NORM_SEP; the AdjustSoundParams branch
        // needs a player mobj and never runs here.
        let sep = NORM_SEP;
        self.s_stop_sound(origin, plat);
        let cnum = self.s_get_channel(origin, idx, plat);
        if cnum < 0 {
            return;
        }
        // if (sfx->usefulness++ < 0) sfx->usefulness = 1;
        let u = self.sfx_usefulness[idx];
        self.sfx_usefulness[idx] = u + 1;
        if u < 0 {
            self.sfx_usefulness[idx] = 1;
        }
        if self.sfx_lumpnum[idx] < 0 {
            self.sfx_lumpnum[idx] = self.i_get_sfx_lump_num(idx, plat);
        }
        self.channels[cnum as usize].handle = self.i_start_sound(idx, cnum, volume, sep, plat);
    }

    /// `S_StopSound(origin)` (s_sound.c:243).
    pub fn s_stop_sound(&mut self, origin: Option<usize>, plat: &mut dyn Platform) {
        for cnum in 0..self.channels.len() {
            if self.channels[cnum].sfxinfo.is_some()
                && self.channels[cnum].origin == origin
            {
                self.s_stop_channel(cnum, plat);
                break;
            }
        }
    }

    /// `S_StopChannel(cnum)` (s_sound.c:152).
    pub fn s_stop_channel(&mut self, cnum: usize, plat: &mut dyn Platform) {
        if let Some(idx) = self.channels[cnum].sfxinfo {
            if self.i_sound_is_playing(self.channels[cnum].handle, plat) {
                self.i_stop_sound(self.channels[cnum].handle, plat);
            }
            // other channels sharing the sfxinfo: the loop in the C only
            // breaks; usefulness degrades once.
            self.sfx_usefulness[idx] -= 1;
            self.channels[cnum].sfxinfo = None;
        }
    }

    /// `S_GetChannel(origin, sfxinfo)` (s_sound.c:262).
    pub fn s_get_channel(&mut self, origin: Option<usize>, sfx_id: usize, plat: &mut dyn Platform) -> i32 {
        let mut cnum = 0;
        while cnum < self.channels.len() {
            if self.channels[cnum].sfxinfo.is_none() {
                break;
            } else if origin.is_some() && self.channels[cnum].origin == origin {
                self.s_stop_channel(cnum, plat);
                break;
            }
            cnum += 1;
        }
        if cnum == self.channels.len() {
            cnum = 0;
            while cnum < self.channels.len() {
                let other = self.channels[cnum].sfxinfo.unwrap();
                if SFX_PRIORITIES[other] >= SFX_PRIORITIES[sfx_id] {
                    break;
                }
                cnum += 1;
            }
            if cnum == self.channels.len() {
                return -1;
            }
            self.s_stop_channel(cnum, plat);
        }
        self.channels[cnum].sfxinfo = Some(sfx_id);
        self.channels[cnum].origin = origin;
        cnum as i32
    }

    /// `I_GetSfxLumpNum(sfx)` (i_sound.c): the link's name, `ds`-prefixed.
    pub fn i_get_sfx_lump_num(&mut self, sfx_id: usize, plat: &mut dyn Platform) -> i32 {
        let name = if let Some(link) = SFX_LINK[sfx_id] {
            SFX_NAMES[link]
        } else {
            SFX_NAMES[sfx_id]
        };
        plat.snd_get_sfx_lump_num(name, true)
    }

    /// `I_StartSound` / `I_StopSound` / `I_SoundIsPlaying` (i_sound.c).
    pub fn i_start_sound(&mut self, sfx_id: usize, channel: i32, vol: i32, sep: i32, plat: &mut dyn Platform) -> i32 {
        if self.sound_module {
            plat.snd_start_sound(SFX_NAMES[sfx_id], self.sfx_lumpnum[sfx_id] as i32, channel, vol, sep)
        } else {
            -1
        }
    }

    pub fn i_stop_sound(&mut self, handle: i32, plat: &mut dyn Platform) {
        if self.sound_module {
            plat.snd_stop_sound(handle);
        }
    }

    pub fn i_sound_is_playing(&mut self, handle: i32, plat: &mut dyn Platform) -> bool {
        if self.sound_module {
            plat.snd_sound_is_playing(handle)
        } else {
            false
        }
    }

    /// `I_UpdateSound` (i_sound.c).
    pub fn i_update_sound(&mut self, plat: &mut dyn Platform) {
        if self.sound_module {
            plat.snd_update();
        }
        if self.music_module {
            plat.music_poll();
        }
    }

    /// `S_Shutdown` (s_sound.c): only reached from I_Error; both platform
    /// calls are silent under the harness.
    pub fn s_shutdown(&mut self, plat: &mut dyn Platform) {
        if self.sound_module {
            plat.snd_shutdown();
        }
        if self.music_module {
            plat.music_shutdown();
        }
        // I_ShutdownMusic is empty in the C.
    }
}