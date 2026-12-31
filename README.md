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
launch command. Lock and Clock discard the lists; a picker hides the editor.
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

```sh
cargo build --locked
cargo test --locked
cargo check --locked --features ui --all-targets
cargo run --locked -- --help
```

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

Localization is prepared through Toolkit translation hooks and host-supplied
localized date/time labels; lawn-auth translations are not shipped or qualified yet.
