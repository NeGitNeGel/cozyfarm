//! Everything that differs between the desktop build and the web build: where the save lives,
//! where start-up options come from, and whether log files and screenshots can be written.
//! Desktop: a save file next to the binary, options from COZY_* environment variables.
//! Web: the save in the browser's localStorage, options from the page URL (?seed=42&day=10),
//! both through small functions that web/index.html provides.

#[cfg(target_arch = "wasm32")]
mod imp {
    extern "C" {
        fn cozy_save_store(ptr: *const u8, len: usize);
        fn cozy_save_len() -> usize;
        fn cozy_save_read(ptr: *mut u8);
        fn cozy_save_clear();
        fn cozy_param(ptr: *const u8, len: usize) -> i32;
    }
    pub fn load_save() -> Option<Vec<u8>> {
        let n = unsafe { cozy_save_len() };
        if n == 0 { return None; }
        let mut buf = vec![0u8; n];
        unsafe { cozy_save_read(buf.as_mut_ptr()) };
        Some(buf)
    }
    pub fn store_save(bytes: &[u8]) { unsafe { cozy_save_store(bytes.as_ptr(), bytes.len()) } }
    pub fn clear_save() { unsafe { cozy_save_clear() } }
    pub fn param(name: &str) -> Option<i32> {
        let v = unsafe { cozy_param(name.as_ptr(), name.len()) };
        (v >= 0).then_some(v)
    }
    pub const FILES: bool = false;
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    const SAVE_FILE: &str = "cozyfarm.sav";
    pub fn load_save() -> Option<Vec<u8>> { std::fs::read(SAVE_FILE).ok() }
    pub fn store_save(bytes: &[u8]) { let _ = std::fs::write(SAVE_FILE, bytes); }
    pub fn clear_save() { let _ = std::fs::remove_file(SAVE_FILE); }
    pub fn param(name: &str) -> Option<i32> {
        std::env::var(format!("COZY_{}", name.to_ascii_uppercase())).ok()?.parse().ok().filter(|v: &i32| *v >= 0)
    }
    pub const FILES: bool = true;
}

pub use imp::{clear_save, load_save, param, store_save, FILES};

/// Start-up options: a fresh world from a given seed, jumped ahead to a day and time of day.
/// Used to share a world (?seed=42) and to take screenshots of a given moment for review.
#[derive(Default, Debug, PartialEq)]
pub struct Options {
    /// Start a new world instead of continuing the save.
    pub new: bool,
    pub seed: Option<u32>,
    /// Simulate ahead to this day (1-based).
    pub day: Option<u32>,
    /// Time of day in percent (0 = midnight, 50 = noon) once `day` is reached.
    pub phase: Option<u32>,
    /// Weather override after the jump: 0 sunny, 1 rain, 2 storm, 3 snow (screenshots only).
    pub weather: Option<u32>,
    /// Starting speed multiplier (1, 4, 16 or 64); 0 starts paused.
    pub speed: Option<u32>,
    /// Hide the welcome card (for screenshots and returning players).
    pub quiet: bool,
}

impl Options {
    pub fn read() -> Self { Self::from(param) }

    pub fn from(get: impl Fn(&str) -> Option<i32>) -> Self {
        let u = |k: &str| get(k).map(|v| v as u32);
        let seed = u("seed");
        let day = u("day").filter(|d| *d >= 1);
        Options {
            // a seed or a jump only makes sense in a fresh world
            new: get("new").is_some_and(|v| v != 0) || seed.is_some() || day.is_some(),
            seed, day,
            phase: u("phase").map(|p| p.min(99)),
            weather: u("weather").filter(|w| *w <= 3),
            speed: u("speed").filter(|s| [0, 1, 4, 16, 64].contains(s)),
            quiet: get("quiet").is_some_and(|v| v != 0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(pairs: &[(&str, i32)]) -> Options {
        Options::from(|k| pairs.iter().find(|p| p.0 == k).map(|p| p.1))
    }

    #[test]
    fn options_from_params() {
        assert_eq!(opts(&[]), Options::default());
        let o = opts(&[("seed", 42), ("day", 10), ("phase", 150), ("weather", 9), ("speed", 4)]);
        assert!(o.new, "a seed starts a new world");
        assert_eq!((o.seed, o.day, o.phase, o.weather, o.speed), (Some(42), Some(10), Some(99), None, Some(4)));
        assert_eq!(opts(&[("speed", 3)]).speed, None, "only the HUD speeds are allowed");
        assert!(opts(&[("new", 1)]).new);
        assert!(!opts(&[("day", 0)]).new, "day 0 is ignored");
    }
}
