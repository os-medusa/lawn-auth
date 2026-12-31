# Stage 1 validation — 2026-12-31

Reference compositor commit:
`965ec96cc9278b8afa682c6fb22920541713675d`
(tree `b9f9157934427aa5cca79b7ea1b384f7ab46cfd1`).
Toolkit branch main locked to
`85f7dcd1fc710a57471da3f6140fc446ff237be4`;
GPUI Fast 0.1.24; rustc 1.101.0 (4fe83d837 2026-12-22).
Cargo.lock SHA-256:
`0fe1af189aa057321a96ffc371fa39ea5dac3ece8d52ea2b986ee4f29beb4ec1`.

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | Passed |
| `cargo test --locked` | 8 passed (6 model + 2 actual executable tests) |
| `cargo check --locked --features ui --all-targets` | Passed |
| `cargo test --locked --features visual-capture --all-targets` | 8 passed, one intentionally ignored renderer test |
| `cargo test --locked --features visual-capture --lib visual::capture_ui -- --ignored --exact --nocapture` | 1 passed, 10 scenarios + scrolled capture using GPUI headless Vulkan (software adapter) |
| Tiny surface scrolling | Actual Toolkit scroll offset positive, before/after frames differ, lower choice visible |
| 150% scale | 880×620 logical surface captured at 1320×930 pixels |
| Mode isolation | Test attempted cross-mode update; rejected; Login-only session/user affordances absent on Lock |
| Label bounds | Control, line separators and invisible direction marks normalized; bounded visible Unicode labels |
| Release CLI | Built; `--version` reports 0.1.0; real modes fail closed with exit 69; preview not accepted |
| Dependency footprint | `cargo tree --locked --no-default-features` prints only lawn-auth; unstripped release CLI 451,472 bytes, dynamic libc/libgcc_s (not a working Auth UI size measurement) |
| Independent review | Read-only review of pinned compositor and independent source review of implementation; issues on short layout, mode metadata, Unicode normalization and fingerprint documentation addressed |

The preview fixture never accepted passwords, tokens or PINs. No live greetd,
PAM, lock, unlock, systemd, seat, real account switching, physical display or
compositor presentation integration was exercised. No other repository was
modified. Real authentication, greeter/lock integration, motion/background
continuity, actual multi-output lifecycle and system restart validation are
**not complete**. See the separate contract proposal in [integration.md](integration.md).

Rendered offscreen screenshots (test data; the plain backing and banner are
from the fixture, not from the compositor or a real desktop):

```text
44e6ba0c32fff13ff689d5c3046beb04fddea0b53f1611ea115e8b35e24fcedc  lock-dark.png
39d4d0a35cd483f1fc575f23707ff340125fd861b4b20838a2c09818accd7a54  lock-disconnected.png
e70a69b432e5b1e30eec6c4edb0f1f2d0e4596c520ac6525a90495a9ffcf0519  lock-short.png
008ac284ef159b9354780a51775822760e5d5b6e8487401b9eed0c913f408dca  lock-tiny-scrolled.png
fdebc0e5609fe241d6c066d44aeda1b38e1be96ce7ac0270d30a70df77370937  lock-tiny.png
b185a79dde78d3a9f8004351868c7370b09c668fa242e5db2279144a6b557fed  lock-verifying.png
762a7d22d3828542c58689de4a7d86146291cbf2ef3c1ecf6bce6db8bc4d491d  login-compact.png
7ff75b50462ef1b514625de153aeacdd749f07000907d7cf4a19833901f52775  login-handoff-pending.png
c2358f02e882e8a653d07466624892bf5356d341947c1f9b70619e5705df8a05  login-large-text.png
a098c195eaca8709c50d69705cab6fe4c8494cdfc2eef1287d63429fbad511ae  login-light.png
b3067f353efc2a5d4bf90e5b318adf20f52f961aad41a6b53f19d72b1982544e  login-waiting.png
```

## Clock-first presentation refinement — 2026-12-31

Following the initial Stage 1 snapshot, Login and Lock now share an ambient
Clock stage and an Authentication stage. The clock stage drops all account
labels and does not mount an input field. The panel stage no longer displays
the clock. A presentation update from the future host alone changes stage;
these tests exercise updates in the isolated fixture, not real key routing.
The contract and real Wallpaper/Lock behavior remain unapproved/unverified.

- `cargo fmt --all -- --check` and `cargo check --locked --features ui --all-targets`: passed.
- `cargo test --locked`: 9 passed (7 model, 2 actual CLI).
- `cargo test --locked --features visual-capture --all-targets`: 9 passed, 1 renderer fixture ignored as designed.
- Explicit offscreen capture: passed, 10 scenario windows, 14 images including
  Login Clock, Lock Clock, panel reveal, return to Clock and tiny scroll.
- Lock Clock before reveal and after return is pixel-identical in this fixture;
  Clock versus panel is different. Clock discards supplied account metadata.
- Independent read-only review found no material issue in the refinement.
  No real authentication, unlock, or transition has been attempted.

Updated screenshots:
```text
ebb365b06ee89047c56d13600ae3af22b13508a5b1ec6f794554b38be324499b  lock-clock-return.png
ebb365b06ee89047c56d13600ae3af22b13508a5b1ec6f794554b38be324499b  lock-clock.png
bff9473d238b4bdfccba21cc99c9f3a56d695ce6fc07429d55629dbdb8ca11c4  lock-dark.png
197e133e266077e81e8ae9055f5e57617c23f6886b4376b2e13178827bb41fc8  lock-disconnected.png
e70a69b432e5b1e30eec6c4edb0f1f2d0e4596c520ac6525a90495a9ffcf0519  lock-short.png
008ac284ef159b9354780a51775822760e5d5b6e8487401b9eed0c913f408dca  lock-tiny-scrolled.png
fdebc0e5609fe241d6c066d44aeda1b38e1be96ce7ac0270d30a70df77370937  lock-tiny.png
6570091fcdbb30e55fbc857f3981f38fb132a8a4048e7d7f9445392d55514f9c  lock-verifying.png
08b20db57eba24dfe5fcc16e9383ea5a833b8b9e9fa0129f5f32b572d2cabfed  login-clock.png
9502fc30cde51ffd416b2864d923e72dfe365c1eed8b74ed228c52e420106dcf  login-compact.png
4645551adaa52de2d4e17a50ee1a4561b2598897f1a01e7aa9a1ba85703cf530  login-handoff-pending.png
c2358f02e882e8a653d07466624892bf5356d341947c1f9b70619e5705df8a05  login-large-text.png
3319b232c6b72e7a3806c406fa0d971fac8e3c5acd691330187344e5a7994047  login-light.png
27029ea3aa3c3d6db526ca33cf327c9b5ee7687915f1ff55294cfb76a6eda743  login-waiting.png
```

## Login choice presentation refinement — 2026-12-31

The Login test view now supports separate user and session choice screens, using
Toolkit radio controls. The list is bounded to 32 visible labels, each at most
64 scalar values; selected indexes are validated and there is no guessed
default. Duplicate labels retain distinct display positions; no system
identifier, launch command or path is accepted. Clock and Lock drop lists.
An open picker hides the credential field; Login without a selected session
also hides it. Real account enumeration, choosing an installed session, and
session start remain the host's responsibility, outside current scope.

- `cargo fmt --all -- --check`, `cargo check --locked --features ui --all-targets`: passed.
- `cargo test --locked`: 11 passed (9 model, 2 CLI).
- `cargo test --locked --features visual-capture --all-targets`: 11 passed,
  1 ignored offscreen fixture; explicit fixture run passed.
- 13 scenario windows, 19 images including separate account/session choice
  screens, a simulated selection of Plasma, account change, and empty sessions.
- Choice widgets in this build are non-interactive. Selection is a synthetic
  host display update in a test, not a live account/session request. No
  credentials, system auth, compositor, or session launch changes.
- Independent read-only review found no material issue in the choice model and
  UI. The follow-up empty-session gate and centered picker were retested.

Updated choice captures:
```text
edfe43723b2b6520e862e036a716764612dd03af8248f8d92a5d27b38bcd813c  login-account-picker-selected.png
d1dbe98b07c431833991d6b7ccfca189aa241488dd90b6b7692775ad43d59328  login-account-picker.png
19560ccf059a37205c5e852effbf0b59e5e5ba8d2a3bf35d4da1fead07061c96  login-session-picker-selected.png
db5467a107ff7cabd95808ba3175147f6b68c019d54c0bf7244f5debec625cf3  login-session-picker.png
ea0adeac1dcef955d3e3510724cafbaaab18c6247ff46d8a270588b9192e705e  login-empty-sessions.png
```

## Login choice list styling — 2026-12-31

The initial radio controls were replaced by passive list rows using the exact
same Toolkit revision and semantic tokens. User rows reuse Toolkit Avatar
with decorative initials; session rows are compact text. The current row uses
the Toolkit accent surface and its bundled check SVG. Selection is reported
through disabled ListBox/ListBoxOption accessibility semantics; the test
presentation does not register selection callbacks or create any capability.
Choice indexes, label bounds, and the secure-host integration boundary are
unchanged. No new dependencies, assets or theme definitions were introduced.

- Formatting, locked model/entrypoint tests (11 passed), UI all-targets check,
  and visual-capture feature tests (11 passed, 1 ignored fixture): passed.
- Explicit headless Vulkan capture: 14 windows, 23 images, including changing
  the highlighted row before closing a picker and a 320×270 surface with
  twelve long user labels. Actual scrolling reaches the final selected row
  with a positive offset; text is elided and the back control is reachable.
- Independent read-only review found no material defects, verified Toolkit
  sources and no authorization/transport change.
- Authentication, session launch, and actual secure presentation remain
  unimplemented; the external compositor contract still awaits agreement.

Updated picker capture hashes:
```text
edfe43723b2b6520e862e036a716764612dd03af8248f8d92a5d27b38bcd813c  login-account-picker-selected.png
617a264c7fd258056a36de0a045cef1c41a99ab93666ba9eaf03c3d5554b59e0  login-account-picker-selection-moved.png
7b499350aae7472ff476f4ef5d397ea2ddfa9b4b3e74823f443e578de6fa1d0b  login-account-picker-tiny-scrolled.png
87a47140bee4b446d83034f572fc4757a5ed4707df1a031b754c8c0eb8567911  login-account-picker-tiny.png
8e7d749261d4b7cc26bc765734b1583152793fa22c5b0c49bd3d009ade3c1ef7  login-account-picker.png
19560ccf059a37205c5e852effbf0b59e5e5ba8d2a3bf35d4da1fead07061c96  login-session-picker-selected.png
0e9786320b6cbeac2b617966d665429c65eae3533c3900c6f7b66a8536756f75  login-session-picker-selection-moved.png
11a9849d41dc970cf9875660d45f263834c2222776805dcd64114b1058b374cf  login-session-picker.png
```

## App-local interactive navigation — 2026-12-31

Auth now emits non-secret `NavigationRequest` events when navigation is
explicitly enabled by its presentation host. The default view stays passive;
the host supplies immutable display snapshots and can reject any request.
The revision is an app-local freshness check, not a transport/security token.
No external protocol was defined or implemented.

The shared UI reuses Toolkit Button, Avatar, check glyph, tokens, and the
Toolkit Root in the test host for normal Tab traversal. The choice panel is a
group of ordinary buttons; selection is announced in the selected button's
description. It does not pretend to implement roving-focus listbox behavior.
Actual GPUI keyboard down/up and pointer dispatch were tested, including
revealing the clock, rejecting a held key and a duplicate keyboard click,
opening each picker, choosing Plasma and Sam Rivera, returning from the picker,
returning to the clock in both Login and Lock, rejecting a stale revision, and
rejecting navigation while the host marks the conversation busy. The fixture
asserts the view cannot change its own snapshot before the host responds.

The earlier generic disabled FieldFrame still received Tab focus in the
interactive fixture. It has been removed entirely until the secure credential
boundary is reviewed. The current placeholder is static text styled with the
Toolkit input/border/muted tokens; no InputState, IME, clipboard, credential
buffer, or auth submission handler is mounted.

- Formatting and locked UI all-targets check passed.
- Default locked tests: 12 passed (10 model + 2 actual CLI).
- Visual feature tests: 12 passed, two explicit renderer tests ignored by
  default. Both explicit tests passed with the headless Vulkan adapter:
  14 display scenario windows/23 images plus 2 interactive navigation
  windows/6 images, for 29 total captures.
- Independent read-only review found no authority or credential regression.
  Addressed listbox semantics, phase-change focus restoration and stale
  revision coverage; reran the entire suite.
- See the missing-interface inventory in [integration.md](integration.md).
  Production modes continue to exit 69; no genuine Login/Lock session has been
  tested, and no other repository was changed.

Interactive fixture capture hashes:
```text
ebb365b06ee89047c56d13600ae3af22b13508a5b1ec6f794554b38be324499b  navigation-Lock-clock.png
fe0f0edf339d33d16b7f3ad88ea639f18d8fcd9dcb38ef6195939de2f95328b6  navigation-Lock-revealed.png
ebb365b06ee89047c56d13600ae3af22b13508a5b1ec6f794554b38be324499b  navigation-Login-clock.png
70ddbd5e08234b856858611093036d126ad73e78bb38f4b604216c367aed5282  navigation-Login-revealed.png
cb721d0362e194e94b243e8bf17166c6c7a5becabd6e78b44eabb8afba89c923  navigation-login-selected.png
29a267200803960f85cd5f32a347c9f6885997fc5f2f1db7515076a014ce87d8  navigation-login-users.png
```
