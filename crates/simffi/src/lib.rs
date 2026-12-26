//! The C interface. Contract: docs/ARCHITECTURE.md; examples: docs/API.md.
//! Every function is safe to call with a null, dropped or unknown handle (it does nothing and returns 0/null).
use simcore::Sim;

pub struct AwSim {
    /// None after a failed start; `text` then says why.
    sim: Option<Sim>,
    text: Vec<u8>,
}

impl AwSim {
    fn say(&mut self, s: String) {
        self.text = s.into_bytes();
        self.text.push(0); // handy for C; not counted in the length
    }
}

unsafe fn text<'a>(p: *const u8, n: u32) -> Result<&'a str, String> {
    if p.is_null() {
        return Err("no text was given".into());
    }
    std::str::from_utf8(std::slice::from_raw_parts(p, n as usize)).map_err(|_| "the text is not valid UTF-8".into())
}

fn boxed(r: Result<Sim, String>) -> *mut AwSim {
    let mut b = Box::new(AwSim { sim: None, text: vec![0] });
    match r {
        Ok(s) => b.sim = Some(s),
        Err(e) => b.say(error(&e)),
    }
    let h = Box::into_raw(b);
    LIVE.lock().unwrap_or_else(|e| e.into_inner()).push(h as usize);
    h
}

/// Handles given out and not dropped yet, so that a dropped or made-up one is answered with "no" instead of a crash.
static LIVE: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());

unsafe fn live<'a>(h: *mut AwSim) -> Option<&'a mut AwSim> {
    let known = LIVE.lock().unwrap_or_else(|e| e.into_inner()).contains(&(h as usize));
    if known { h.as_mut() } else { None }
}

fn error(e: &str) -> String {
    // Escaped by hand to keep this crate free of dependencies.
    let mut s = String::from("{\"error\":\"");
    for c in e.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            c if (c as u32) < 32 => s.push(' '),
            c => s.push(c),
        }
    }
    s + "\"}"
}

#[no_mangle]
pub extern "C" fn aw_version() -> u32 {
    1
}

/// Memory for passing text in. Free with `aw_free` and the same size.
#[no_mangle]
pub extern "C" fn aw_alloc(n: u32) -> *mut u8 {
    Box::into_raw(vec![0u8; n.max(1) as usize].into_boxed_slice()) as *mut u8
}

/// # Safety
/// `p` must come from `aw_alloc(n)` with the same `n`.
#[no_mangle]
pub unsafe extern "C" fn aw_free(p: *mut u8, n: u32) {
    if !p.is_null() {
        drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n.max(1) as usize)));
    }
}

/// Never null. If the data was bad, `aw_ok` is 0 and `aw_text` holds {"error": "..."}.
/// # Safety
/// `bundle` must point to `len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn aw_new(bundle: *const u8, len: u32, seed: u64) -> *mut AwSim {
    boxed(text(bundle, len).and_then(|b| Sim::new(b, seed)))
}

/// # Safety
/// Both pointers must point to as many readable bytes as stated.
#[no_mangle]
pub unsafe extern "C" fn aw_load(bundle: *const u8, len: u32, save: *const u8, save_len: u32) -> *mut AwSim {
    boxed(text(bundle, len).and_then(|b| text(save, save_len).and_then(|s| Sim::load(b, s))))
}

/// 1 when the handle holds a running world.
/// # Safety
/// `h` must come from `aw_new` or `aw_load`.
#[no_mangle]
pub unsafe extern "C" fn aw_ok(h: *mut AwSim) -> i32 {
    live(h).is_some_and(|h| h.sim.is_some()) as i32
}

/// # Safety
/// `h` must come from `aw_new` or `aw_load` and is dead afterwards.
#[no_mangle]
pub unsafe extern "C" fn aw_drop(h: *mut AwSim) {
    let mut l = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = l.iter().position(|x| *x == h as usize) {
        l.remove(i);
        drop(Box::from_raw(h));
    }
}

/// # Safety
/// `h` must be a live handle.
#[no_mangle]
pub unsafe extern "C" fn aw_step(h: *mut AwSim, ticks: u32) {
    if let Some(s) = live(h).and_then(|h| h.sim.as_mut()) {
        s.step(ticks);
    }
}

/// The text left by the last call. Valid until the next call on this handle.
/// # Safety
/// `h` must be a live handle; `out_len` null or writable.
#[no_mangle]
pub unsafe extern "C" fn aw_text(h: *mut AwSim, out_len: *mut u32) -> *const u8 {
    let Some(h) = live(h) else { return std::ptr::null() };
    if let Some(n) = out_len.as_mut() {
        *n = h.text.len() as u32 - 1;
    }
    h.text.as_ptr()
}

/// # Safety
/// `h` must be a live handle.
#[no_mangle]
pub unsafe extern "C" fn aw_text_len(h: *mut AwSim) -> u32 {
    live(h).map(|h| h.text.len() as u32 - 1).unwrap_or(0)
}

unsafe fn ask(h: *mut AwSim, f: impl FnOnce(&mut Sim) -> Result<String, String>) -> i32 {
    let Some(h) = live(h) else { return -2 };
    let Some(s) = h.sim.as_mut() else { return -2 };
    match f(s) {
        Ok(t) => {
            h.say(t);
            0
        }
        Err(e) => {
            h.say(error(&e));
            -1
        }
    }
}

/// # Safety
/// `h` must be a live handle, `json` must point to `len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn aw_command(h: *mut AwSim, json: *const u8, len: u32) -> i32 {
    ask(h, |s| s.command(text(json, len)?).map(|v| v.to_string()))
}
/// # Safety
/// As `aw_command`.
#[no_mangle]
pub unsafe extern "C" fn aw_query(h: *mut AwSim, json: *const u8, len: u32) -> i32 {
    ask(h, |s| s.query(text(json, len)?).map(|v| v.to_string()))
}
/// # Safety
/// `h` must be a live handle.
#[no_mangle]
pub unsafe extern "C" fn aw_snapshot(h: *mut AwSim) -> i32 {
    ask(h, |s| Ok(s.snapshot()))
}
/// # Safety
/// `h` must be a live handle.
#[no_mangle]
pub unsafe extern "C" fn aw_events(h: *mut AwSim) -> i32 {
    ask(h, |s| {
        let l: Vec<String> = s.events().iter().map(|v| v.to_string()).collect();
        Ok(format!("[{}]", l.join(",")))
    })
}
/// # Safety
/// `h` must be a live handle.
#[no_mangle]
pub unsafe extern "C" fn aw_save(h: *mut AwSim) -> i32 {
    ask(h, |s| s.save_checked())
}
/// # Safety
/// `h` must be a live handle.
#[no_mangle]
pub unsafe extern "C" fn aw_hash(h: *mut AwSim) -> u64 {
    live(h).and_then(|h| h.sim.as_ref()).map(|s| s.hash()).unwrap_or(0)
}
