# Lawn Auth

A standalone Rust presentation application for Lawn's login and lock screens.
One binary, `lawn-auth`, with distinct Login and Lock modes. The compositor
remains the owner of the secure screen, input, backgrounds, and session state;
greetd/PAM remain the authentication authorities. Lawn Shell is not required.

**Stage 1: presentation only.** The baseline compositor
[`965ec96cc9278b8afa682c6fb22920541713675d`](https://github.com/os-medusa/lawn-compositor/commit/965ec96cc9278b8afa682c6fb22920541713675d)
does not expose an external secure UI role for Login or Lock. The production
binary fails closed with an explanatory error for either mode. It never
creates an ordinary window pretending to be a lock screen, never connects to
a live greeter or PAM, and cannot unlock or start a session. The compositor's
existing native UI remains untouched.

## Architecture

```text
greetd / PAM (existing authentication owners)
           ↕  existing native backend
Lawn Compositor (secure scene, output, input, transition owner)
           ↕  external presentation contract REQUIRED, not implemented
lawn-auth (Login/Lock presentation, shared Toolkit UI)
```

Login and Lock share two separately rendered presentation stages: a clock
and date on the host-owned background, followed by the account/conversation
panel. The clock stage discards account labels and never mounts an editor.
Only a host-supplied update changes the stage. An explicitly enabled view can
emit non-secret navigation requests (reveal, back, open/choose a list row);
the isolated fixture responds to these requests with synthetic display
snapshots. There is no real wake, account switch, login, or unlock. Login also has separate account and
session list presentations. Lists come from the future host, are bounded
visible labels with a selected index, and contain no account identifier or
launch command. Lock and Clock discard the account/session lists; a picker hides the editor.
If no session is selected, Login does not display the password placeholder.
No credential editor is mounted, including in the interactive UI fixture.

The presentation accepts only display information: selected account label and
avatar initials, localized date/time, choice labels and the current display
phase. It has no credential buffer, success/result channel or session-control
method. Its transparent root leaves the compositor's scene visible. The
offscreen fixture supplies a plain themed backing surface and an explicit
test banner, not a replacement wallpaper.

See [source review and proposed integration boundary](docs/integration.md)
for evidence, limitations, and the inventory of missing compositor interfaces. The future
Appearance source of truth is the shared Framework client to the proposed
AccountsService extension; no new service, local appearance store, background
renderer or direct privileged configuration access is added here.

## Build and verify

`Cargo.lock` is generated locally rather than committed. Ordinary `cargo build`
resolves the dependency graph automatically when needed. Subsequent locked
validation uses those exact resolved versions. For a distributable build,
resolve once before the locked release compilation and retain the generated
lock with the build receipt; do not regenerate it between build and verification.

```sh
cargo build
cargo test --locked
cargo check --locked --features ui --all-targets
cargo run --locked -- --help
```

The optional UI build needs the platform ICU development library and pkg-config
(for example ICU on Arch or libicu-dev on Debian), using Toolkit's existing
native-locale feature. The default binary remains dependency-free.

The tiny default binary has no GUI dependencies because the production
presentation transport has not been agreed. The `ui` feature builds the
shared renderer. The renderer uses Lawn Toolkit's current semantic tokens,
avatar, button, bundled check glyph and localization hooks, without a second component
library. No dependency on X11, XWayland, DRM/KMS or Lawn Shell is introduced.

Offscreen UI-only verification (requires native GPUI headless rendering,
Vulkan adapter and font support):

```sh
LAWN_AUTH_CAPTURE_DIR=/tmp/lawn-auth-capture \
  cargo test --locked --features visual-capture visual::capture_ui \
  -- --ignored --exact --nocapture
```

An additional isolated navigation test dispatches actual GPUI pointer and
keyboard events against the shared UI, with a synthetic host subscriber:
```sh
LAWN_AUTH_CAPTURE_DIR=/tmp/lawn-auth-capture \
  cargo test --locked --features visual-capture visual::navigation_ui \
  -- --ignored --exact --nocapture
```
The test-only fixture renders Login and Lock in light/dark modes, multiple
logical output dimensions, short output and large fonts, and scales, and waiting, prompt, verification,
declined, disconnected and handoff-pending presentations. It never accepts
a credential or asserts actual authentication succeeded. Normal builds do
not include the fixture. Integration gates are separately documented.

License: GPL-3.0-only, consistent with the reviewed compositor's license.
No compositor source or proprietary images are bundled.

## Localization

Auth uses Toolkit's existing language selection and the separate GNU gettext
domain `lawn-auth`, without changing Toolkit's own translations or the
application-wide default domain. The Russian catalog contains all Auth-owned
visible and accessibility messages; English source strings are the fallback
for unsupported languages or missing translations. Account/session names,
keyboard labels and date/time labels are host display data, not translation
keys.

Compile and stage the catalog with GNU gettext tools (`msgfmt`):

```sh
DESTDIR=/path/to/staging PREFIX=/usr scripts/install-translations.sh
```

This installs `share/locale/ru/LC_MESSAGES/lawn-auth.mo` under the selected
prefix. A future presentation host calls `lawn_auth::localization::init(cx)`
before mounting AuthView (or `init_at(cx, trusted_catalog_root)` for staged
installations). It preserves an existing Toolkit ApplicationLanguage state;
the host can apply approved language changes through Toolkit's
`ApplicationLanguage::apply_in`. No new translation daemon, private locale
store, system configuration write or authentication transport is introduced.

Run the isolated localization/UI fixture against the installed catalog:

```sh
LAWN_AUTH_LOCALE_ROOT=/path/to/staging/usr/share/locale \
LAWN_AUTH_CAPTURE_DIR=/tmp/lawn-auth-localized \
  cargo test --locked --features visual-capture --lib \
  localization::tests::catalog_and_live_ui -- --ignored --exact --nocapture
```

It verifies every Auth message through Toolkit, including English fallback,
and captures the view after a live locale change. As with the other renderer
fixtures, it does not contact a real authentication service.

## Presentation options

- **Live clock:** the host may opt into the local, minute-resolution clock
  with Toolkit's ICU regional formatter, or keep supplied labels. It wakes
  only while Clock is visible, with one cancelable minute-boundary timer.
  See [live clock behavior and verification](docs/live-clock.md).
- **Motion:** the host may select `MotionPreference::Full`, for a bounded
  incoming-stage animation using Toolkit's Animation. The default is reduced
  motion, and GPUI's reduced-motion setting cancels any active animation.
  No old stage is retained, no frame is requested at rest, and urgent
  display states cancel the transition. The compositor still owns wallpaper,
  secure output presentation, and desktop transitions.
- **Avatars:** the host can supply predecoded Toolkit RasterImages for the
  current row and Login choices; no files, URLs or decoders are involved.
  Payload limits are 256×256 for the primary image and 128×128 for picker
  rows (not total CPU/GPU memory). The view clears images on snapshot change,
  and the owner can explicitly invalidate an unchanged display snapshot.
- **Navigation:** Toolkit buttons support pointer and Tab/Shift-Tab;
  Up/Down/Home/End focus a choice, and Enter/Space activate it. A choice
  changes only when the host supplies a new snapshot. The bounded list uses
  its actual Toolkit scroll geometry to reveal keyboard focus, including
  on small screens. Multiple view instances share the Toolkit theme, not
  account/session selection or display state.

For isolated renderer verification with the same environment as above,
run the explicit ignored tests `motion_visual::incoming_stage_motion`,
`visual::picker_keyboard_scroll`, `visual::surface_independence_ui`,
`visual::avatar_ui`, `view::clock_view_tests::live_clock_capture`,
and `visual::capture_ui` (one invocation each). The normal feature suite
checks the GPUI accessibility tree and the clock's task lifecycle, too.
No physical multi-output, greeter/PAM, or compositor recovery claim is made.

### Keyboard-layout display choices

Both Login and Lock can display an owner-supplied list of keyboard-layout
labels and the observed current selection. If choices are unavailable the
read-only host label remains passive. The clock retains neither. The shared
picker hides the password placeholder, and only emits a revision-bound
non-secret request to open/choose/back (display index, never XKB identifier).
A synthetic fixture can acknowledge a request by publishing new labels; the
view does not switch the system keyboard, read keymaps, enumerate layouts or
change input/authorization policy. Any future actual selection must be
validated and confirmed by the existing keyboard/seat owner (#8/#11/#18).

Run the keyboard choice and shared theme fixtures separately with the same
headless renderer and capture environment:

```sh
cargo test --locked --features visual-capture --lib \
  keyboard_visual::keyboard_choice_ui -- --ignored --exact --nocapture
cargo test --locked --features visual-capture --test appearance_fixture \
  live_toolkit_theme_on_same_auth_view -- --ignored --exact --nocapture
```

The second fixture switches the existing Toolkit Theme in the same Auth view
and checks the fixed host backdrop, unchanged presentation model, and
rendered accent. The simulated host owns the fallback choice; no new
Appearance service or persistence is added.
