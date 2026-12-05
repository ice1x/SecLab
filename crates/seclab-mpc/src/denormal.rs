//! Flush-to-zero for the duration of a process call.
//!
//! Denormal floats in feedback paths (filters, delays, reverbs decaying toward zero) are
//! dramatically slower on the MPC's ARM cores. The MPC's 32-bit products enable flush-to-zero
//! themselves but the 64-bit ones do not (SDK `host-contract.md`), so the plugin sets it around
//! every `processReplacing` and restores the host's mode afterwards.

/// Enables flush-to-zero while alive; restores the previous floating-point mode on drop.
pub struct FlushDenormals {
    saved: usize,
}

impl FlushDenormals {
    /// Turns flush-to-zero on for the current thread.
    #[must_use]
    pub fn new() -> Self {
        let saved = read_mode();
        write_mode(saved | FTZ_BITS);
        Self { saved }
    }
}

impl Default for FlushDenormals {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for FlushDenormals {
    fn drop(&mut self) {
        write_mode(self.saved);
    }
}

/// AArch64 `FPCR.FZ` (bit 24).
#[cfg(target_arch = "aarch64")]
const FTZ_BITS: usize = 1 << 24;

#[cfg(target_arch = "aarch64")]
fn read_mode() -> usize {
    let v: usize;
    // SAFETY: reading FPCR has no side effects.
    unsafe { std::arch::asm!("mrs {}, fpcr", out(reg) v, options(nomem, nostack)) };
    v
}

#[cfg(target_arch = "aarch64")]
fn write_mode(v: usize) {
    // SAFETY: only the rounding/flush control bits of this thread's FPCR change.
    unsafe { std::arch::asm!("msr fpcr, {}", in(reg) v, options(nomem, nostack)) };
}

/// ARMv7 VFP `FPSCR.FZ` (bit 24).
#[cfg(target_arch = "arm")]
const FTZ_BITS: usize = 1 << 24;

#[cfg(target_arch = "arm")]
fn read_mode() -> usize {
    let v: usize;
    // SAFETY: reading FPSCR has no side effects.
    unsafe { std::arch::asm!("vmrs {}, fpscr", out(reg) v, options(nomem, nostack)) };
    v
}

#[cfg(target_arch = "arm")]
fn write_mode(v: usize) {
    // SAFETY: only the flush/rounding control bits of this thread's FPSCR change; the
    // condition flags it also holds are not live across this statement.
    unsafe { std::arch::asm!("vmsr fpscr, {}", in(reg) v, options(nomem, nostack)) };
}

/// x86-64 `MXCSR.FTZ | MXCSR.DAZ` (desktop builds used by the tests and the host simulator).
#[cfg(target_arch = "x86_64")]
const FTZ_BITS: usize = 0x8040;

#[cfg(target_arch = "x86_64")]
fn read_mode() -> usize {
    let mut v: u32 = 0;
    // SAFETY: stmxcsr writes 4 bytes to the given address, which is `v`.
    unsafe { std::arch::asm!("stmxcsr [{}]", in(reg) &mut v, options(nostack)) };
    v as usize
}

#[cfg(target_arch = "x86_64")]
fn write_mode(v: usize) {
    let v = v as u32;
    // SAFETY: ldmxcsr reads 4 bytes from `v`; it only changes this thread's SSE control.
    unsafe { std::arch::asm!("ldmxcsr [{}]", in(reg) &v, options(nostack, readonly)) };
}

#[cfg(not(any(target_arch = "aarch64", target_arch = "arm", target_arch = "x86_64")))]
const FTZ_BITS: usize = 0;

#[cfg(not(any(target_arch = "aarch64", target_arch = "arm", target_arch = "x86_64")))]
fn read_mode() -> usize {
    0
}

#[cfg(not(any(target_arch = "aarch64", target_arch = "arm", target_arch = "x86_64")))]
fn write_mode(_v: usize) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hint::black_box;

    fn tiny() -> f32 {
        // A result below f32::MIN_POSITIVE: subnormal unless flushed.
        black_box(f32::MIN_POSITIVE) / black_box(4.0)
    }

    #[cfg(any(target_arch = "aarch64", target_arch = "arm", target_arch = "x86_64"))]
    #[test]
    fn subnormal_results_flush_to_zero_inside_the_guard_only() {
        assert!(tiny() > 0.0, "subnormals exist before the guard");
        {
            let _ftz = FlushDenormals::new();
            assert_eq!(tiny(), 0.0, "flushed while the guard is alive");
        }
        assert!(tiny() > 0.0, "the previous mode is restored on drop");
    }
}
