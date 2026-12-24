// SPDX-License-Identifier: GPL-3.0-or-later
//! Smaller services of the console: is all installed, dates, dialogs, trophies, films, and everything online. The console is
//! never online here, and each online function says so with an error; none pretends.
use crate::{ours::{note, posix, world}, threads::text};
use std::{collections::HashMap, sync::atomic::{AtomicI32, Ordering::SeqCst}, time::{Duration, SystemTime}};

extern "sysv64" fn done() -> i32 { 0 }
extern "sysv64" fn one() -> i32 { 1 }

// ---- is all of the title installed: yes, one part, on the fast disk
extern "sysv64" fn installed_open(out: *mut i32, _with: u64) -> i32 { unsafe { *out = 1 }; 0 }
extern "sysv64" fn installed_parts(_h: i32, out: *mut u16, most: u32, n: *mut u32) -> i32 { unsafe { if !out.is_null() && most > 0 { *out = 0 } *n = 1 }; 0 }
extern "sysv64" fn installed_where(_h: i32, _parts: *const u16, n: u32, out: *mut u8) -> i32 { unsafe { std::slice::from_raw_parts_mut(out, n as usize) }.fill(3); 0 }

// ---- the console's own news: none
extern "sysv64" fn status(out: *mut [u8; 136]) -> i32 { unsafe { *out = [0; 136] }; 0 }
extern "sysv64" fn no_news(_out: u64) -> i32 { 0x80a1_0004u32 as i32 }
extern "sysv64" fn extras(_label: u32, _list: u64, _most: u32, n: *mut u32) -> i32 { note("bought extras: we say there are none"); if !n.is_null() { unsafe { *n = 0 } } 0 }

// ---- dates: microseconds since the first day of the year 1
const TO_1970: u64 = 62_135_596_800_000_000;
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Date { year: u16, month: u16, day: u16, hour: u16, minute: u16, second: u16, micro: u32 }
fn days(y: i64, m: i64, d: i64) -> i64 { let (y, m) = if m < 3 { (y - 1, m + 9) } else { (y, m - 3) }; 365 * y + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + d - 1 - 306 } // since 1.1.0001
fn tick(d: &Date) -> u64 { (days(d.year as i64, d.month as i64, d.day as i64) as u64 * 86400 + d.hour as u64 * 3600 + d.minute as u64 * 60 + d.second as u64) * 1_000_000 + d.micro as u64 }
fn date(t: u64) -> Date {
    let (n, us) = (t / 86_400_000_000, t % 86_400_000_000);
    let z = n as i64 + 306;
    let era = z / 146097; let e = z % 146097;
    let y = (e - e / 1460 + e / 36524 - e / 146096) / 365;
    let k = e - (365 * y + y / 4 - y / 100); let m = (5 * k + 2) / 153;
    let (day, month) = (k - (153 * m + 2) / 5 + 1, if m < 10 { m + 3 } else { m - 9 });
    let s = us / 1_000_000;
    Date { year: (y + era * 400 + (month <= 2) as i64) as u16, month: month as u16, day: day as u16, hour: (s / 3600) as u16, minute: (s / 60 % 60) as u16, second: (s % 60) as u16, micro: (us % 1_000_000) as u32 }
}
fn now() -> u64 { TO_1970 + SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_micros() as u64 }
extern "sysv64" fn local_now(out: *mut Date) -> i32 { unsafe { out.write_unaligned(date(now())) }; 0 }
extern "sysv64" fn get_tick(d: *const Date, out: *mut u64) -> i32 { unsafe { out.write_unaligned(tick(&d.read_unaligned())) }; 0 }
extern "sysv64" fn set_tick(out: *mut Date, t: *const u64) -> i32 { unsafe { out.write_unaligned(date(t.read_unaligned())) }; 0 }
extern "sysv64" fn same_tick(from: *const u64, to: *mut u64) -> i32 { unsafe { *to = *from }; 0 }
extern "sysv64" fn now_tick(out: *mut u64) -> i32 { unsafe { *out = now() }; 0 }
extern "sysv64" fn ticks_a_second() -> u32 { 1_000_000 }
extern "sysv64" fn set_seconds(out: *mut Date, s: i64) -> i32 { unsafe { out.write_unaligned(date((TO_1970 as i64 + s * 1_000_000) as u64)) }; 0 }
extern "sysv64" fn day_of_week(y: i32, m: i32, d: i32) -> i32 { ((days(y as i64, m as i64, d as i64) + 1) % 7) as i32 }

// ---- dialogs. Nothing is shown; each is over as soon as it is opened.
static DIALOG: AtomicI32 = AtomicI32::new(1);
extern "sysv64" fn dialog_open(_with: u64) -> i32 { println!("NOTE  a dialog was opened; it is over at once"); crate::run::show_here(); DIALOG.store(3, SeqCst); 0 }
extern "sysv64" fn dialog_status() -> i32 { DIALOG.load(SeqCst) }
extern "sysv64" fn dialog_end() -> i32 { DIALOG.store(1, SeqCst); 0 }
/// Asking for words: the answer is always the same name.
extern "sysv64" fn words_open(with: *const u8, _more: u64) -> i32 {
    let (most, to) = unsafe { ((with.add(0x24) as *const u32).read(), (with.add(0x28) as *const *mut u16).read()) };
    note("the title asked for words to be typed; it gets \"Hunter\"");
    for (i, c) in "Hunter\0".encode_utf16().enumerate().take(most as usize + 1) { unsafe { *to.add(i) = c } }
    0
}
extern "sysv64" fn words_status() -> i32 { 2 }
extern "sysv64" fn words_result(out: *mut [u32; 4]) -> i32 { unsafe { *out = [0; 4] }; 0 }

// ---- trophies: noted, not kept
extern "sysv64" fn trophy_thing(out: *mut i32) -> i32 { unsafe { *out = 1 }; 0 }
extern "sysv64" fn trophy(_with: i32, _h: i32, which: i32, all: *mut i32) -> i32 { println!("SAYS  trophy {which}"); if !all.is_null() { unsafe { *all = -1 } } 0 }
extern "sysv64" fn trophy_unknown() -> i32 { 0x8055_1600u32 as i32 }

// ---- films: not shown. The player does all a player does, but each film is over after a tenth of a second.
// The title hands over a function and hears through it: 2 the film is known, 3 it plays, 1 it is over. It waits for these.
struct Film { with: u64, tell: Option<extern "sysv64" fn(u64, i32, i32, u64)>, plays: std::sync::Mutex<Option<std::time::Instant>> }
impl Film { fn say(&self, what: i32) { println!("      film: report {what}"); if let Some(f) = self.tell { f(self.with, what, 0, 0) } } }
/// The reports come from a thread of the player and a moment later, as on the console: the title is still busy with the call.
fn film_later(p: &'static Film, what: i32) { let _ = crate::threads::start(crate::threads::main_attr(), "film".into(), Box::new(move || { std::thread::sleep(Duration::from_millis(30)); p.say(what); 0 }), |_| ()); }
extern "sysv64" fn film_player(with: *const u64) -> u64 {
    note("films are not shown: each is over at once");
    let (object, f) = unsafe { (*with.add(10), *with.add(11)) };
    let tell = if f == 0 { None } else { Some(unsafe { std::mem::transmute::<u64, extern "sysv64" fn(u64, i32, i32, u64)>(f) }) };
    crate::memory::keep_low(Film { with: object, tell, plays: std::sync::Mutex::new(None) }) as *const _ as u64
}
extern "sysv64" fn film_open(p: &'static Film, name: *const u8) -> i32 { println!("FILE  film: {}", text(name)); crate::pad::opened(&text(name)); film_later(p, 2); 0 }
extern "sysv64" fn film_start(p: &'static Film) -> i32 { *p.plays.lock().unwrap() = Some(std::time::Instant::now()); film_later(p, 3); 0 }
extern "sysv64" fn film_stop(p: &'static Film) -> i32 { let played = p.plays.lock().unwrap().take().is_some(); if played { film_later(p, 1); } 0 }
extern "sysv64" fn film_active(p: &'static Film) -> bool {
    let began = *p.plays.lock().unwrap();
    let on = began.is_some_and(|t| t.elapsed() < Duration::from_millis(100));
    if began.is_some() && !on { film_stop(p); }
    on
}
/// Two streams: a picture of 1920 by 1080 and sound with two channels.
#[repr(C)]
struct Stream { kind: u32, room: u32, about: [u32; 4], long: u64, from: u64 }
extern "sysv64" fn film_streams() -> i32 { 2 }
extern "sysv64" fn film_stream(_p: u64, n: u32, out: *mut Stream) -> i32 {
    let (kind, about) = match n { 0 => (0, [1920, 1080, (16.0f32 / 9.0).to_bits(), 0]), 1 => (1, [2, 48000, 4096, 0]), _ => return 0x806a_0001u32 as i32 };
    unsafe { out.write(Stream { kind, room: 0, about, long: 100, from: 0 }) };
    0
}
extern "sysv64" fn film_time() -> u64 { 0 }

// ---- online: signed out
extern "sysv64" fn signed_out() -> i32 { note("online: a request was made; the answer is \"signed out\""); 0x8055_0006u32 as i32 }
extern "sysv64" fn no_net() -> i32 { posix(50); note("network: a request was made; the answer is that there is none"); 0x8041_0132u32 as i32 }
extern "sysv64" fn net_error() -> *mut i32 { crate::ours::error_place() }
extern "sysv64" fn net_state(out: *mut i32) -> i32 { unsafe { *out = 0 }; 0 }
extern "sysv64" fn net_wait(_q: i32, _news: u64, _most: i32, us: i32) -> i32 { if us < 0 { loop { std::thread::sleep(Duration::from_secs(3600)) } } std::thread::sleep(Duration::from_micros(us as u64)); 0 }
extern "sysv64" fn swap16(v: u16) -> u16 { v.swap_bytes() }
extern "sysv64" fn swap32(v: u32) -> u32 { v.swap_bytes() }
extern "sysv64" fn compare_ids(a: *const [u8; 16], b: *const [u8; 16]) -> i32 { if unsafe { *a == *b } { 0 } else { 0x8055_0605u32 as i32 } }
extern "sysv64" fn no_device() -> i32 { 0x8026_0106u32 as i32 }
extern "sysv64" fn no_mouse() -> i32 { 0x80df_0005u32 as i32 }

/// The disc's list of parts that are not copied yet: all are.
extern "sysv64" fn on_disk(_path: u64, _at: u64, _n: u64, a: *mut u32, b: *mut u32, c: *mut u32) -> i32 { let _ = world(); unsafe { for p in [a, b, c] { if !p.is_null() { *p = 0 } } } 0x8110_0004u32 as i32 }

pub fn list(out: &mut HashMap<&'static str, u64>) {
    macro_rules! add { ($($n:ident $f:expr,)*) => { $(out.insert(stringify!($n), $f as *const () as u64);)* } }
    macro_rules! all { ($f:expr => $($n:ident)*) => { $(out.insert(stringify!($n), $f as *const () as u64);)* } }
    add![scePlayGoInitialize done, scePlayGoOpen installed_open, scePlayGoGetChunkId installed_parts, scePlayGoGetLocus installed_where, scePlayGoSetInstallSpeed done,
        sceSystemServiceGetStatus status, sceSystemServiceReceiveEvent no_news, sceSystemServiceLaunchWebBrowser signed_out, sceUserServiceTerminate done, sceAppContentGetAddcontInfoList extras,
        sceRtcGetCurrentClockLocalTime local_now, sceRtcGetTick get_tick, sceRtcSetTick set_tick, sceRtcConvertUtcToLocalTime same_tick, sceRtcConvertLocalTimeToUtc same_tick, sceRtcGetCurrentNetworkTick now_tick,
        sceRtcGetTickResolution ticks_a_second, sceRtcSetTime_t set_seconds, sceRtcGetDayOfWeek day_of_week,
        sceMsgDialogOpen dialog_open, sceMsgDialogUpdateStatus dialog_status, sceMsgDialogTerminate dialog_end, sceSaveDataDialogOpen dialog_open, sceSaveDataDialogUpdateStatus dialog_status, sceSaveDataDialogTerminate dialog_end,
        sceImeDialogInit words_open, sceImeDialogGetStatus words_status, sceImeDialogGetResult words_result, sceImeDialogTerm done, sceImeDialogAbort done,
        sceNpTrophyCreateContext trophy_thing, sceNpTrophyCreateHandle trophy_thing, sceNpTrophyRegisterContext done, sceNpTrophyUnlockTrophy trophy, sceNpTrophyGetGameInfo trophy_unknown, sceNpTrophyGetTrophyInfo trophy_unknown,
        sceAvPlayerInit film_player, sceAvPlayerPostInit done, sceAvPlayerAddSource film_open, sceAvPlayerIsActive film_active, sceAvPlayerGetVideoDataEx done, sceAvPlayerGetAudioData done, sceAvPlayerCurrentTime film_time, sceAvPlayerStreamCount film_streams, sceAvPlayerGetStreamInfo film_stream, sceAvPlayerStart film_start, sceAvPlayerStop film_stop,
        sceNetErrnoLoc net_error, sceNetCtlGetState net_state, sceNetEpollWait net_wait, sceNetHtons swap16, sceNetNtohs swap16, sceNetHtonl swap32, sceNetNtohl swap32, sceNpCmpNpId compare_ids, sceNpCmpOnlineId compare_ids,];
    all![done => sceAvPlayerSetLooping sceAvPlayerClose  sceAvPlayerPause sceAvPlayerResume sceAvPlayerEnableStream
        sceNetTerm sceNetPoolDestroy sceNetEpollControl sceNetEpollDestroy sceNetEpollAbort sceNetCtlRegisterCallback sceNetCtlUnregisterCallback sceSslTerm sceHttpTerm sceHttpAbortWaitRequest
        sceNpUnregisterStateCallback sceNpUnregisterPlusEventCallback sceNpWebApiTerminate sceNpMatching2Initialize sceNpMatching2Terminate sceNpSignalingInitialize sceNpSignalingTerminate
        sceNpProfileDialogTerminate sceNpCommerceDialogTerminate sceVoiceEnd sceMouseClose sceAudioInClose];
    all![one => sceNetEpollCreate sceNpWebApiInitialize];
    all![signed_out => sceNpProfileDialogUpdateStatus sceNpProfileDialogGetResult sceNpProfileDialogOpen sceNpCommerceDialogOpen sceNpCommerceDialogUpdateStatus
        sceNpLookupCreateTitleCtx sceNpLookupDeleteTitleCtx sceNpLookupAbortRequest sceNpLookupDeleteRequest sceNpLookupCreateAsyncRequest sceNpLookupPollAsync sceNpLookupNpId
        sceNpWebApiReadData sceNpWebApiCreateContext sceNpWebApiCreatePushEventFilter sceNpWebApiRegisterPushEventCallback sceNpWebApiAbortRequest sceNpWebApiUnregisterPushEventCallback sceNpWebApiDeletePushEventFilter sceNpWebApiDeleteContext
        sceNpWebApiDeleteRequest sceNpWebApiCreateRequest sceNpWebApiSendRequest sceNpWebApiGetHttpStatusCode sceNpWebApiUtilityParseNpId sceNpWebApiGetHttpResponseHeaderValueLength sceNpWebApiGetHttpResponseHeaderValue
        sceNpMatching2RegisterContextCallback sceNpMatching2CreateContext sceNpMatching2ContextStart sceNpMatching2GetServerId sceNpMatching2SetDefaultRequestOptParam sceNpMatching2RegisterRoomEventCallback sceNpMatching2RegisterSignalingCallback
        sceNpMatching2RegisterLobbyEventCallback sceNpMatching2JoinLobby sceNpMatching2LeaveLobby sceNpMatching2ContextStop sceNpMatching2DestroyContext sceNpMatching2SearchRoom sceNpMatching2GetLobbyInfoList sceNpMatching2GetWorldInfoList
        sceNpMatching2SignalingGetPingInfo sceNpMatching2CreateJoinRoom sceNpMatching2JoinRoom sceNpMatching2LeaveRoom sceNpMatching2KickoutRoomMember sceNpMatching2GrantRoomOwner sceNpMatching2SetRoomDataInternal sceNpMatching2SetRoomDataExternal
        sceNpMatching2SetRoomMemberDataInternal sceNpMatching2SignalingGetConnectionStatus
        sceNpSignalingCreateContext sceNpSignalingDeleteContext sceNpSignalingDeactivateConnection sceNpSignalingActivateConnection sceNpSignalingGetConnectionStatus
        sceNpGetGamePresenceStatus sceNpNotifyPlusFeature sceNpPollAsync sceNpCheckNpAvailability sceNpCreateAsyncRequest sceNpGetParentalControlInfo sceNpAbortRequest sceNpDeleteRequest sceNpCheckPlus sceNpGetOnlineId sceNpGetNpId
        sceNpAuthPollAsync sceNpAuthCreateAsyncRequest sceNpAuthGetAuthorizationCode sceNpAuthDeleteRequest
        sceNpScoreCreateNpTitleCtx sceNpScoreDeleteNpTitleCtx sceNpScoreCreateRequest sceNpScoreGetRankingByNpIdPcId sceNpScoreDeleteRequest sceNpScoreGetRankingByRange sceNpScoreSetPlayerCharacterId sceNpScoreGetGameData sceNpScoreRecordScore
        sceNpScoreGetBoardInfo sceNpScoreAbortRequest sceNpScoreRecordGameData sceNpScoreCensorComment sceNpScoreSanitizeComment];
    all![no_net => sceNetSocket sceNetSocketClose sceNetRecv sceNetSend sceNetInetPton sceNetConnect sceNetBind sceNetListen sceNetAccept sceNetSetsockopt sceNetShutdown sceNetResolverCreate sceNetResolverStartNtoa sceNetResolverDestroy sceNetSendto
        sceNetGetsockname sceNetRecvfrom sceNetGetsockopt sceNetSocketAbort sceNetInetNtop sceNetResolverStartAton sceNetCtlGetNatInfo sceNetCtlGetInfo
        sceHttpCreateConnectionWithURL sceHttpCreateRequestWithURL sceHttpSetRequestContentLength sceHttpDeleteRequest sceHttpDeleteConnection sceHttpGetStatusCode sceHttpGetResponseContentLength sceHttpReadData sceHttpSendRequest];
    all![no_device => sceVoiceInit sceVoiceDeletePort sceVoiceCreatePort sceVoiceConnectIPortToOPort sceVoiceStart sceVoiceStop sceVoiceDisconnectIPortFromOPort sceVoiceGetPortInfo sceVoiceReadFromOPort sceVoiceWriteToIPort sceAudioInInput sceAudioInOpen];
    all![no_mouse => sceMouseOpen sceMouseRead];
    let _ = on_disk as *const ();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_there_and_back() {
        let d = Date { year: 2026, month: 12, day: 23, hour: 9, minute: 1, second: 2, micro: 3 };
        assert_eq!((date(tick(&d)), date(TO_1970), date(0).year, day_of_week(2026, 12, 23)), (d, Date { year: 1970, month: 1, day: 1, hour: 0, minute: 0, second: 0, micro: 0 }, 1, 3));
        for n in 0..5000u64 { let t = n * 86_400_000_000 * 151; assert_eq!(tick(&date(t)), t); }
    }
}
