use std::{
    sync::LazyLock,
    time::{Duration, Instant},
};

use anyhow::{Context, Result};
use gpui::FrameRequestSource;
use gpui_util::ResultExt;
use windows::Win32::{
    Foundation::HWND,
    Graphics::Dwm::{DWM_TIMING_INFO, DwmFlush, DwmGetCompositionTimingInfo},
    System::Performance::QueryPerformanceFrequency,
};

static QPC_TICKS_PER_SECOND: LazyLock<u64> = LazyLock::new(|| {
    let mut frequency = 0;
    // SAFETY: The output pointer is valid for the duration of the call.
    if unsafe { QueryPerformanceFrequency(&mut frequency) }.is_err() {
        return 0;
    }
    frequency.try_into().unwrap_or_default()
});

const VSYNC_INTERVAL_THRESHOLD: Duration = Duration::from_millis(1);
const DEFAULT_VSYNC_INTERVAL: Duration = Duration::from_micros(16_666); // ~60Hz

pub(crate) struct VSyncProvider {
    interval: Duration,
    f: Box<dyn Fn() -> bool>,
    last_wait_ended: Option<Instant>,
}

impl VSyncProvider {
    pub(crate) fn new() -> Self {
        let interval = get_dwm_interval()
            .context("Failed to get DWM interval")
            .log_err()
            .unwrap_or(DEFAULT_VSYNC_INTERVAL);
        let f = Box::new(|| unsafe { DwmFlush().is_ok() });
        Self {
            interval,
            f,
            last_wait_ended: None,
        }
    }

    pub(crate) fn wait_for_vsync(&mut self) -> FrameRequestSource {
        let wait_started = Instant::now();
        let wait_succeeded = (self.f)();
        let elapsed = wait_started.elapsed();
        // DwmFlush and DCompositionWaitForCompositorClock returns very early
        // instead of waiting until vblank when the monitor goes to sleep or is
        // unplugged (nothing to present due to desktop occlusion). We use 1ms as
        // a threshold for the duration of the wait functions and fallback to
        // Sleep() if it returns before that. This could happen during normal
        // operation for the first call, but it shouldn't happen often.
        //
        // A thread that starts waiting late has only the rest of the refresh to
        // wait for. At 240 Hz that is under 1ms as soon as the thread is 3.2ms
        // late, and sleeping would then skip another refresh. Half an interval
        // spent elsewhere is enough to keep this loop from spinning.
        let started_late = self.last_wait_ended.is_some_and(|ended| {
            wait_started.saturating_duration_since(ended) >= self.interval / 2
        });
        let source = if wait_succeeded && (elapsed >= VSYNC_INTERVAL_THRESHOLD || started_late) {
            FrameRequestSource::NativeCallback
        } else {
            log::trace!("VSyncProvider::wait_for_vsync() took less time than expected");
            std::thread::sleep(self.interval);
            FrameRequestSource::LocalSchedule
        };
        self.last_wait_ended = Some(Instant::now());
        source
    }
}

fn get_dwm_interval() -> Result<Duration> {
    let mut timing_info = DWM_TIMING_INFO {
        cbSize: std::mem::size_of::<DWM_TIMING_INFO>() as u32,
        ..Default::default()
    };
    unsafe { DwmGetCompositionTimingInfo(HWND::default(), &mut timing_info) }?;
    Ok(refresh_interval(&timing_info, *QPC_TICKS_PER_SECOND))
}

fn refresh_interval(timing: &DWM_TIMING_INFO, frequency: u64) -> Duration {
    // DWM has reported a qpcRefreshPeriod of 60 ticks. In that case use the
    // refresh rate in frames per second, inverted to seconds per frame.
    retrieve_duration(timing.qpcRefreshPeriod, frequency)
        .or_else(|| {
            retrieve_duration(
                timing.rateRefresh.uiDenominator.into(),
                timing.rateRefresh.uiNumerator.into(),
            )
        })
        .unwrap_or(DEFAULT_VSYNC_INTERVAL)
}

fn retrieve_duration(counts: u64, ticks_per_second: u64) -> Option<Duration> {
    if counts > ticks_per_second {
        return None;
    }

    // Scale before dividing. The frequency may be below one MHz or fractional
    // in MHz. Reject implausible intervals before narrowing or sleeping.
    let micros = (u128::from(counts) * 1_000_000).checked_div(ticks_per_second.into())?;
    (micros >= VSYNC_INTERVAL_THRESHOLD.as_micros()).then(|| Duration::from_micros(micros as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timing(period: u64, numerator: u32, denominator: u32) -> DWM_TIMING_INFO {
        let mut timing = DWM_TIMING_INFO {
            qpcRefreshPeriod: period,
            ..Default::default()
        };
        timing.rateRefresh.uiNumerator = numerator;
        timing.rateRefresh.uiDenominator = denominator;
        timing
    }

    #[test]
    fn qpc_frequency_need_not_be_a_whole_number_of_mhz() {
        assert_eq!(
            refresh_interval(&timing(240_000, 120, 1), 14_400_000),
            Duration::from_micros(16_666)
        );
    }

    #[test]
    fn implausible_qpc_period_uses_the_fractional_refresh_rate() {
        for period in [60, 10_000_001] {
            assert_eq!(
                refresh_interval(&timing(period, 60_000, 1001), 10_000_000),
                Duration::from_micros(16_683)
            );
        }
    }

    #[test]
    fn one_second_is_valid_but_missing_timing_uses_the_default() {
        assert_eq!(
            refresh_interval(&timing(10_000_000, 0, 0), 10_000_000),
            Duration::from_secs(1)
        );
        assert_eq!(
            refresh_interval(&timing(0, 0, 0), 0),
            DEFAULT_VSYNC_INTERVAL
        );
    }

    #[test]
    fn successful_compositor_wait_reports_native_callback() {
        let mut provider = VSyncProvider {
            interval: Duration::ZERO,
            f: Box::new(|| {
                std::thread::sleep(VSYNC_INTERVAL_THRESHOLD * 2);
                true
            }),
            last_wait_ended: None,
        };

        assert_eq!(
            provider.wait_for_vsync(),
            FrameRequestSource::NativeCallback
        );
    }

    #[test]
    fn failed_compositor_wait_reports_local_schedule_even_after_threshold() {
        let mut provider = VSyncProvider {
            interval: Duration::ZERO,
            f: Box::new(|| {
                std::thread::sleep(VSYNC_INTERVAL_THRESHOLD * 2);
                false
            }),
            last_wait_ended: None,
        };

        assert_eq!(provider.wait_for_vsync(), FrameRequestSource::LocalSchedule);
    }

    /// A compositor wait that returns at once, `since_last_wait` after the previous one ended.
    fn short_wait(since_last_wait: Duration, succeeded: bool) -> FrameRequestSource {
        let mut provider = VSyncProvider {
            interval: Duration::from_millis(4),
            f: Box::new(move || succeeded),
            last_wait_ended: Instant::now().checked_sub(since_last_wait),
        };
        provider.wait_for_vsync()
    }

    #[test]
    fn a_late_thread_does_not_skip_another_refresh() {
        assert_eq!(
            short_wait(Duration::from_micros(3_500), true),
            FrameRequestSource::NativeCallback
        );
        assert_eq!(
            short_wait(Duration::from_micros(3_500), false),
            FrameRequestSource::LocalSchedule
        );
    }

    #[test]
    fn a_compositor_that_never_waits_does_not_spin() {
        let mut provider = VSyncProvider {
            interval: Duration::from_millis(1),
            f: Box::new(|| true),
            // The first wait has nothing to compare with. A time to come keeps a slow test
            // machine from making the second one look late.
            last_wait_ended: None,
        };
        assert_eq!(provider.wait_for_vsync(), FrameRequestSource::LocalSchedule);
        provider.last_wait_ended = Some(Instant::now() + Duration::from_secs(60));
        assert_eq!(provider.wait_for_vsync(), FrameRequestSource::LocalSchedule);
    }
}
