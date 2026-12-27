// Windows can show the same picture on the laptop and the projector ("Duplicate"). Then the church would see the
// operator's desk, and Celer can't find a second screen for the slides. This gives the projector a picture of its own ("Extend").

const DUPLICATE: u32 = 2;

// Three functions of Windows itself. Paths and modes are lists it fills in; we only need the last answer, which arrangement is used.
#[link(name = "user32")]
unsafe extern "system" {
    fn GetDisplayConfigBufferSizes(flags: u32, paths: *mut u32, modes: *mut u32) -> i32;
    fn QueryDisplayConfig(flags: u32, path_count: *mut u32, paths: *mut [u32; 18], mode_count: *mut u32, modes: *mut [u64; 8], arrangement: *mut u32) -> i32;
    fn SetDisplayConfig(path_count: u32, paths: *const [u32; 18], mode_count: u32, modes: *const [u64; 8], flags: u32) -> i32;
}

/// How Windows uses the connected screens. None: it doesn't say, for example while a cable is being plugged in.
fn arrangement() -> Option<u32> {
    let in_use = 4; // QDC_DATABASE_CURRENT, the only question that is answered with the arrangement
    let (mut path_count, mut mode_count, mut found) = (0, 0, 0);
    // SAFETY: Windows writes at most as many paths (72 bytes each) and modes (64 bytes each) as the two counts say, and both lists are that long.
    unsafe {
        if GetDisplayConfigBufferSizes(in_use, &mut path_count, &mut mode_count) != 0 {
            return None;
        }
        let mut paths = vec![[0u32; 18]; path_count as usize];
        let mut modes = vec![[0u64; 8]; mode_count as usize];
        let answer = QueryDisplayConfig(in_use, &mut path_count, paths.as_mut_ptr(), &mut mode_count, modes.as_mut_ptr(), &mut found);
        (answer == 0).then_some(found)
    }
}

/// Gives the projector a picture of its own when it repeats the operator's screen. Does nothing otherwise.
pub fn separate() -> Result<(), String> {
    if arrangement() != Some(DUPLICATE) {
        return Ok(());
    }
    let extend = 0x80 | 0x4; // SDC_APPLY, SDC_TOPOLOGY_EXTEND: the same as Windows + P, Extend
    // SAFETY: with these flags Windows takes no lists, only the two flags.
    match unsafe { SetDisplayConfig(0, std::ptr::null(), 0, std::ptr::null(), extend) } {
        0 => Ok(()),
        code => Err(format!("The projector is showing this whole screen, and Windows did not let Celer change that (error {code}). Press Windows + P and choose Extend.")),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn windows_answers_with_a_known_arrangement() {
        // 1 this screen only, 2 duplicate, 4 extend, 8 second screen only. A computer without a screen gives no answer.
        assert!(super::arrangement().is_none_or(|found| [1, 2, 4, 8].contains(&found)));
    }
}
