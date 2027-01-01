# Optional live clock presentation

`AuthView::new` continues to display the host-provided `Presentation.time`
and `Presentation.date`. A presentation owner can explicitly use the app's
local clock instead:

```rust
let view = cx.new(|cx| {
    AuthView::new(presentation, window, cx)
        .with_live_clock(lawn_auth::clock::HourCycle::Locale, cx)
});
```

`HourCycle::Locale` uses Lawn Toolkit's shared regional language/hour cycle;
`TwelveHour` and `TwentyFourHour` select an explicit presentation-local cycle.
`set_live_clock_hour_cycle` changes that selection without altering the host
snapshot. The optional UI feature enables Toolkit's native ICU locale
formatter. The tiny default binary still has no GUI or ICU dependencies.
Date and time are separate labels, and the display never shows seconds.
Toolkit resolves the actual local wall time, including midnight and daylight
saving transitions; an invalid wall time leaves the bounded host labels
visible. This does not read or write a separate preference store, system
clock, or external service.

Only a host-selected Clock stage starts the timer and subscribes to changes
in the existing Toolkit `ApplicationLanguage` global. The first label is
sampled immediately. Each wake recomputes the next local minute boundary
from a new wall-clock sample; the timer uses an absolute monotonic deadline
from that sample, not a fixed periodic tick or animation frame. Leaving the
Clock stage (or dropping the view) cancels the task and observer. A clock
change only notifies the rendered view; it cannot update the host snapshot,
presentation revision, stage, navigation, or authentication authority.

A wall-clock correction is observed at the next scheduled wake (no more
than one minute later in a running event loop). The owner can also call
`refresh_live_clock` on an already-authorized resume/timezone notification
for immediate refresh and re-alignment. No background polling or new event
transport is introduced.

Validation:

```sh
# On a fresh checkout, first run cargo build as in README.
cargo test --locked --features ui clock::tests
cargo test --locked --features visual-capture view::clock_view_tests

# Optional native offscreen screenshots before/after a scheduled minute:
LAWN_AUTH_CAPTURE_DIR=/tmp/lawn-auth-live-clock \
  cargo test --locked --features visual-capture view::clock_view_tests::live_clock_capture \
  -- --ignored --exact --nocapture
```

The deterministic tests cover POSIX fallback, 12/24-hour formatting,
regional locale, minute-boundary math, local midnight, DST changes in both
directions, forward/backward wall-clock corrections, host label preservation,
existing application-language changes, and timer/observer lifecycle and presentation revision using real GPUI test
entities. Named timezone checks spawn a fresh test process rather than
changing the shared process environment. These are presentation tests only,
not a live Login/Lock transport or an authentication test.
