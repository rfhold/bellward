//! Stops a script that takes too long. Luau's own interrupt only comes at loops and calls, and a
//! long line of plain statements has neither, so every single instruction is counted here.
//! The stop makes the script yield for good, which `pcall` cannot catch. Where a yield is not
//! possible, as inside `table.sort`, it is an error that comes again at the next instruction.
use mlua::{Lua, Thread, ffi, lua_State};
use std::{cell::Cell, ffi::c_int, time::Duration, time::Instant};

/// Instructions in one think.
pub const STEPS_MOST: u32 = 30_000;
/// Time in one think. Normal scripts need a twentieth of it, and `STEPS_MOST` comes first.
pub const TIME_MOST: Duration = Duration::from_micros(1000);
/// Bytes of one machine. About 0.6 MB of it are the libraries.
pub const MEMORY_MOST: usize = 3 << 20;
/// Room above it for one large piece, so that the view always fits.
const SPARE: usize = 1 << 20;
/// Cycles after which the clock is read even between the usual looks at it.
const LONG: u64 = 40_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    Steps,
    Time,
    Memory,
}
struct Watch {
    on: Cell<bool>,
    stop: Cell<Option<Stop>>,
    steps: Cell<u32>,
    began: Cell<Option<(Instant, Duration)>>,
    spent: Cell<Duration>,
    cycles: Cell<u64>,
    /// Counter at the start of this piece and its longest single step.
    from: Cell<u64>,
    longest: Cell<u64>,
    /// The longest step of the pieces before.
    held: Cell<Duration>,
}
thread_local! {
    static WATCH: Watch = const {
        Watch {
            on: Cell::new(false),
            stop: Cell::new(None),
            steps: Cell::new(0),
            began: Cell::new(None),
            spent: Cell::new(Duration::ZERO),
            cycles: Cell::new(0),
            from: Cell::new(0),
            longest: Cell::new(0),
            held: Cell::new(Duration::ZERO),
        }
    };
}

/// Watch every script thread of this machine.
pub(crate) fn install(lua: &Lua) -> mlua::Result<()> {
    lua.set_memory_limit(MEMORY_MOST + SPARE)?;
    lua.exec_raw_lua(|raw| {
        // SAFETY: the callbacks live as long as the machine, and both functions are 'static.
        unsafe {
            let calls = ffi::lua_callbacks(raw.state());
            (*calls).interrupt = Some(interrupt);
            (*calls).debugstep = Some(step);
        }
    });
    Ok(())
}
pub(crate) fn follow(thread: &Thread) {
    // SAFETY: the thread is alive, and the flag is only read when it runs.
    unsafe { ffi::lua_singlestep(thread.state(), 1) }
}
/// A new think begins.
pub(crate) fn fresh() {
    WATCH.with(|w| {
        w.stop.set(None);
        w.steps.set(0);
        w.spent.set(Duration::ZERO);
        w.held.set(Duration::ZERO);
    });
}
/// Run a piece of the script on the watch.
pub(crate) fn during<R>(run: impl FnOnce() -> R) -> R {
    WATCH.with(|w| {
        w.began.set(Some((Instant::now(), worked())));
        w.cycles.set(cycles());
        w.from.set(w.cycles.get());
        w.longest.set(0);
        w.on.set(true);
        let result = run();
        w.on.set(false);
        if let Some((began, work)) = w.began.take() {
            let mut passed = began.elapsed();
            // Only a long piece is worth asking how much of it was our own.
            if passed > TIME_MOST / 10 {
                w.held.set(w.held(passed, cycles()));
                passed = passed.min(worked().saturating_sub(work));
            }
            w.spent.set(w.spent.get() + passed);
        }
        result
    })
}
pub(crate) fn stopped() -> Option<Stop> {
    WATCH.with(|w| w.stop.get())
}

unsafe extern "C-unwind" fn step(state: *mut lua_State, _: *mut ffi::lua_Debug) {
    // SAFETY: called by the machine with its running thread.
    unsafe {
        if over(state) {
            halt(state);
        }
    }
}
unsafe extern "C-unwind" fn interrupt(state: *mut lua_State, gc: c_int) {
    // SAFETY: as above. The collector cannot be stopped in the middle.
    unsafe {
        if gc < 0 && over(state) {
            halt(state);
        }
    }
}
unsafe fn over(state: *mut lua_State) -> bool {
    WATCH.with(|w| {
        if !w.on.get() {
            return false;
        }
        if w.stop.get().is_some() {
            return true;
        }
        let steps = w.steps.get() + 1;
        w.steps.set(steps);
        let now = cycles();
        let gap = now.saturating_sub(w.cycles.get());
        w.longest.set(w.longest.get().max(gap));
        // What takes much memory at once also takes long, so nothing is missed in between.
        let look = steps & 15 == 0 || gap > LONG;
        let stop = if steps > STEPS_MOST {
            Some(Stop::Steps)
        } else if look && w.late(now) {
            Some(Stop::Time)
        } else if look && unsafe { ffi::lua_totalbytes(state, -1) } > MEMORY_MOST {
            Some(Stop::Memory)
        } else {
            None
        };
        w.cycles.set(now);
        w.stop.set(stop);
        stop.is_some()
    })
}
/// Nothing with a destructor may live here: both ways out skip it.
unsafe fn halt(state: *mut lua_State) {
    unsafe {
        if ffi::lua_isyieldable(state) != 0 {
            ffi::lua_yield(state, 0);
        } else {
            ffi::lua_rawcheckstack(state, 2);
            ffi::lua_pushliteral(state, c"stopped");
            ffi::lua_error(state);
        }
    }
}
impl Watch {
    fn late(&self, now: u64) -> bool {
        let Some((began, work)) = self.began.get() else {
            return false;
        };
        let passed = began.elapsed();
        let left = (TIME_MOST + self.held(passed, now)).saturating_sub(self.spent.get());
        // A busy computer may have put this thread aside. That is not the script's doing.
        passed > left && worked().saturating_sub(work) > left
    }
    /// The longest step of this think, up to half the limit. It is not counted: a busy computer can hold up any step,
    /// even in the time of this thread. The limits in `library.luau` keep real ones short.
    fn held(&self, passed: Duration, now: u64) -> Duration {
        let all = now.saturating_sub(self.from.get()).max(1) as f64;
        let share = (self.longest.get() as f64 / all).min(1.);
        self.held
            .get()
            .max(passed.mul_f64(share))
            .min(TIME_MOST / 2)
    }
}

#[cfg(target_arch = "x86_64")]
fn cycles() -> u64 {
    // SAFETY: every x86_64 has this counter. It only says when to look at the real clock.
    unsafe { core::arch::x86_64::_rdtsc() }
}
#[cfg(not(target_arch = "x86_64"))]
fn cycles() -> u64 {
    use std::sync::OnceLock;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

/// Time this thread really ran.
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
fn worked() -> Duration {
    #[repr(C)]
    struct Spec {
        seconds: i64,
        nanos: i64,
    }
    unsafe extern "C" {
        fn clock_gettime(clock: c_int, spec: *mut Spec) -> c_int;
    }
    const THREAD: c_int = 3;
    let mut spec = Spec {
        seconds: 0,
        nanos: 0,
    };
    // SAFETY: `Spec` is the timespec of 64 bit Linux.
    unsafe { clock_gettime(THREAD, &mut spec) };
    Duration::new(spec.seconds as u64, spec.nanos as u32)
}
#[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
fn worked() -> Duration {
    use std::sync::OnceLock;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed()
}
