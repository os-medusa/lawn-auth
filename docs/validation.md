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

## Combined independent Auth UI stage — 2026-12-31

Parent snapshot: `82ae907596a424bb90761c0f569e503a1a79e143`.
Toolkit remains `85f7dcd1fc710a57471da3f6140fc446ff237be4`;
GPUI Fast 0.1.24. The optional `native-locale` feature adds only Toolkit's
same-revision `lawn-locale-icu` package (no new registry package).
Cargo.lock SHA-256:
`cee1a8aa56aa6eddc1d32a5ebeca841f1dfdc3869c4cb7834df9f88310e3f12e`.
The default dependency tree is still the root crate alone.

Completed and independently reviewed:

- Host-opt-in one-shot incoming motion (180 ms, Toolkit OutCubic);
  reduced-motion preference and disconnected/urgent state cancel it.
  Renderer start/middle/end differ; zero next-frame callbacks at rest.
- Live local clock with Toolkit ICU, 12/24 hour choices, regional format,
  midnight and both DST directions; a single per-visible-view cancelable
  minute-boundary task, no task while Auth panel is shown. Re-read corrected
  wall time at the next wake, or immediately on owner refresh; no snapshot
  or revision mutation from time or locale updates.
- All 23 UI/accessibility messages translated through the Toolkit gettext
  domain, live Russian switch, identical English fallback screenshot. GNU
  msgfmt 0.23.1 `--check` passed; staged catalog SHA-256
  `4b6d92cd335a85aaaa09d0d248e6cbcdeb2078d7203fa0a20e077ebd464f45db`.
  No system files installed during tests.
- Bounded predecoded Toolkit avatars, stale snapshot and clock rejection,
  current image cap 256×256, row image cap 128×128; up to 2.25 MiB raw
  image payload (not total process/renderer memory). Explicit identical-
  snapshot invalidation retires the local revision, pictures and focus.
  No account image paths, decoder or loader implemented.
- Compact, short, portrait, HiDPI and large-font layout, long label
  ellipsis and localized 12-hour text sizing; three simultaneous test
  surfaces retain independent state. Actual GPUI accessibility tree has
  descriptive controls and no credential editor; ordinary grouped
  buttons have pointer, Tab/Shift-Tab and Up/Down/Home/End navigation.
  Offscreen last row and Back are exposed by actual Toolkit scroll geometry;
  tested positive offset change when Tab focuses Back, then Shift-Tab and
  activation of the final offered row. No local authority or credential action.

Final combined verification (package cache cleaned before the integrated
build; every explicit fixture subsequently rerun on the final source):

| Check | Outcome |
| --- | --- |
| Format / locked UI check all targets | Passed |
| Locked default test suite | 13 passed, no failures |
| Locked visual-capture all targets (serial) | 24 passed, eight intentionally ignored renderer fixtures |
| Eight explicit renderer tests: capture, navigation, picker keyboard scroll, surface independence, avatar, localization, motion, live clock | All eight passed; 50 images captured |
| Independent review | No material issues; final snapshot invalidation and resolved Tab observation reviewed separately |
| Combined test transcript SHA-256 | `8c6f44bf06be08e8d94fdb9a0cc2954ad611d32a9b585c492180804637cdaeda` |

32 distinct feature-suite tests passed, including the eight explicit
headless renderer tests; the 13 default tests overlap that suite.
Capture files are fixture-only artifacts generated by the test command.
No alternate graphics stack, credentials, real greeter/PAM, session launch,
physical protected output, or lock/unlock integration was exercised.
Real external Login/Lock remains blocked by the compositor interfaces
tracked in [#8](https://github.com/os-medusa/lawn-compositor/issues/8)
and individual issues #9–#13. Only Lawn Auth code was edited.

Final capture hashes:
```text
28128528116a29fe6bf7312b7c81bf2fade7a8813f845963127b760a54e1d1c7  avatar-picker.png
e98c43a67ae16a88ec967cdb3ec131ebb61b087f53c4f5d761af5c67fb0a31e9  avatar-predecoded.png
9dacb87c7b1ff9c12e257c8586f732d12395e0596270a863e581472414323d6d  live-clock-12h-tiny-next-minute.png
b82dc68f48d2ff18d913d9acb04b7a2ecc8d66ddc7f6ba9ca1d9fd471e78ac90  live-clock-12h-tiny.png
2c2519c9d894b14f9c12ab5b834daad54c915cec75c120aeae2a552d49d37d62  live-clock-24h-next-minute.png
3b5a98e4c5cb27389b20aadb6c26757f098c3fdd146251b07451bd12e9846c6c  live-clock-24h.png
da38b120d21fdada6d197b3ae5434bda10ca62f9465938ad20dd1290167fc0b7  localization-clock-ru.png
50aa709d69437638458466e3550331fa45907adb59414e1245460c8a7b124fc7  localization-login-en.png
50aa709d69437638458466e3550331fa45907adb59414e1245460c8a7b124fc7  localization-login-fallback.png
f89a6bca782a38ae6426a2f6316194e7beae0e001a93beddf7369b1b9a80005d  localization-login-ru.png
e75aedbca839682248e00485a91e8da400b545a830f91912f41157458563243c  localization-sessions-ru.png
49b91d6ed25e23d8a8b94289afd81049b018b93199e6240ed6c6887dac002546  localization-users-ru.png
34ab00415bcc3e289c02dc6f52d60093bdba5f211b8212af57edb9ec78c21b68  lock-clock-return.png
34ab00415bcc3e289c02dc6f52d60093bdba5f211b8212af57edb9ec78c21b68  lock-clock.png
bcacf3299cb86ddeb914317bfe2f9d3e0c882068d8fb657a96fa4628f76bf5e5  lock-dark.png
197e133e266077e81e8ae9055f5e57617c23f6886b4376b2e13178827bb41fc8  lock-disconnected.png
ec20cef7b1f9eb7fa6ba935d7adc9eaa36c857a3a11bdda8fd11b0fd9ace7603  lock-short.png
a1b67400c1aacf46a74050c55c9972eb042fbdab1f93f5529d23d60b319757ca  lock-tiny-scrolled.png
0ce778ae72c4e88e6cf30656f04c138ef9b9904644fd942033a11fa115372b13  lock-tiny.png
127f5d13af1469547672e90f7d35d703b0f90527e642ff4766e03b5299075eea  lock-verifying.png
4be5b12b223ea4935413999c21d9adadd4d066e494f1e4b7404ef5e91c9236d8  login-account-picker-selected.png
5350e02e45777be5614afa7fe2c536f1659705e400cbbcbb5e3fdf665e48bb20  login-account-picker-selection-moved.png
0bb8a9e939b21a8ef66e1beb0daaa4df64b98b58ac39b0fb27d8d1f811c1f63e  login-account-picker-tiny-scrolled.png
c2a9b86f25701c3125fd67362e917007f3027ceab944e970767bbf2350fef1fd  login-account-picker-tiny.png
a7687ccbcc30fea34519a47f4abca9cb50689f31a5015657de059395bf3e0770  login-account-picker.png
db1f60449315f13454877f78bf02967b61a120b702072af654bfbf76397f0290  login-clock.png
899093ae0fe723122ad5e600eaf646344f0a5561ba1428686b283a69a06eda6e  login-compact.png
c9e64072c001965b8b6a7043e8100ec364c761c2eeb11db5d3c314ea7c047d65  login-empty-sessions.png
a9573cce88a875f2b935b1fb55aec968a73fdebae1c126d59e473ad19a48aba4  login-handoff-pending.png
09262073b3423e1f69856730fe5f54a5865231642a46029829de6ce925b52bee  login-large-text.png
4ce2f28db57bf66ec1b1b27db36b648de0dab99b59257f90f02fcce353d7b0d7  login-light.png
34b66e35807badd23ac71b3600af069d61d669ab54cc92fbd7b2931480b1c59b  login-session-picker-selected.png
a867a0a5ee7d9668dc068450ddcda2f288acf0a3ee34421d7379bc47e9ce7f9a  login-session-picker-selection-moved.png
b3bdfef858ee54aa03f3150f419c306c3c58c533ea1cefcac64da25c2a7d1c36  login-session-picker.png
ff983293f2b33c27f4b8890add02a3561af72b60439bc30e23ce2ca75e900020  login-waiting.png
9af7ddaba1ba531cca921c8db240093726aa92861dbb8df22d22e61cec3359c8  motion-incoming-end.png
1fdce574382ea7479a124d1c9f27c63f6c6afefa1823aa35e7800616ffae284f  motion-incoming-middle.png
7f710a2c1f0cda7b344f2d24da644f97bb40acf64e1eb76d2ae161e2f860cf59  motion-incoming-start.png
34ab00415bcc3e289c02dc6f52d60093bdba5f211b8212af57edb9ec78c21b68  navigation-Lock-clock.png
5ccd6d5f7dd2f56bbaaba70ed5eea9c85684a5a50a117cb45b547ef819b93e3f  navigation-Lock-revealed.png
34ab00415bcc3e289c02dc6f52d60093bdba5f211b8212af57edb9ec78c21b68  navigation-Login-clock.png
5c8c0f104ecde60f8ba4270c213886f4965b2f27833921ae753b05b0b273ceac  navigation-Login-revealed.png
bf000d05bfc17e95a916df13d2eebb3b47700c0d5432db03f1c510562c7da291  navigation-login-selected.png
238e6fa2dfc504d0bf32151fdfbf99893d9cf64fcf7c907e859075d274046782  navigation-login-users.png
5458ab3c8881863829147e68e4645d6d22b563cfd30157730c1739b9c36be91a  picker-keyboard-back.png
1c2cfe068108c4994c86ed7935723af5acf6ddab69924d98326d2ac830a7485e  picker-keyboard-end.png
9d9241daaf06839a1be51d6c14c7a6b4715ce1a3bdbc962ebefc8d628c616705  surface-hidpi.png
00cc7002fa29eb4a836b1f0ba97fa21694ac5654665d483162c33a4368361245  surface-portrait.png
94b83434e6645a2b20721abc4b45ee4def6ba7fe424f953674e717cd2b7df516  surface-short-updated.png
69dff55053c3a1ae258abf9a69f5e2ae36576de521e94dbd876d4813edc260fe  surface-short.png
```

## Continued standalone presentation validation — 2026-12-31

Base Auth commit `666b0d0dc206c80a5cc12a6f088dd3c3d4104576`.
Compositor coordination reference `384f24991a75d17f6428cd6e7796ddfe544499a7`.
Toolkit/GPUI pins and Cargo.lock are unchanged from the preceding section.

- Added bounded host-supplied keyboard-layout choices for both modes, with
  current-layout fallback and revisioned display-only navigation. Actual
  switching remains with the future host. The Russian catalog now covers 24
  Auth-owned messages; staged catalog SHA-256:
  `ef14ca15389c282ed4138bf4c9e14cf84d89115fd0dfc52efae9919d1785841d`.
- Retired partial UI gestures on snapshot replacement; focus stays on
  surviving controls and returns to the Auth root if the active control
  disappears, without stealing deliberate blur or host sibling focus.
  Nine GPUI lifecycle regressions cover these cases; they exercise only
  presentation requests, not credential handling or authorization.
- Proved live Toolkit theme and accent updates on the same Login/Lock view,
  including a synthetic host-selected fallback and a fixed backdrop.
  Appearance sourcing before login remains blocked by compositor #13.
- Independent review identified a focus-loss regression on removed layout
  controls and picker rows; the final fix and regression tests were reviewed.

| Check | Outcome |
|---|---|
| Format, diff check, locked UI check all targets, staged translations | Passed |
| Locked default tests | 14 passed |
| Locked visual-capture all targets (serial) | 34 passed, 10 intentionally ignored renderer fixtures |
| All ten explicitly invoked renderer fixtures (including keyboard layout and live shared theme) | Passed, 63 captures |
| Independent follow-up review | Passed, no remaining blocking findings |
| Final combined transcript SHA-256 | `df629ebd15b647e127c950e78205157c540968d9c8df6d27e4d9ce86e183e0db` |

44 distinct feature-suite tests passed; the 14 default tests overlap those.
The offscreen tests still use GPUI's headless Vulkan renderer; no real
greetd/PAM, protected physical presentation, keyboard layout switch, account
switch, or Lock/Unlock was attempted. The production entrypoint remains
fail-closed. Existing compositor issues remain open for those interfaces.

Final captures (test fixtures, not production screen captures):
```text
5ddccfdecc22e3546d731945382389027396eca5fc1349e6845d975bb92cffdb  appearance-Lock-dark.png
25fb38f79b593d68928e3fe9c65c44b3ae1336b2b22c238d94bc89ad3f09cd4a  appearance-Lock-host-fallback.png
25fb38f79b593d68928e3fe9c65c44b3ae1336b2b22c238d94bc89ad3f09cd4a  appearance-Lock-light.png
20ae285f710fc3aa8bfdacbe5965347b413caa415b177d6aae4a26c7ada7c6ba  appearance-Login-dark.png
8491c7e182f56feec757954201364dac0551bea4699fbff49723a5c88c264331  appearance-Login-host-fallback.png
8491c7e182f56feec757954201364dac0551bea4699fbff49723a5c88c264331  appearance-Login-light.png
0431e01546ba93b06732e8d000838f4fe1bc5a24c806ef52b1b3dc51acff968d  appearance-account-b.png
e6d30d43b59eb06a2901ab15564053ef9ff1d64d2107d79bfa262cb2eaf6d150  appearance-picker-green.png
3859b118b2d2841dda5168dc85bc4791cef6654f85414a9e70de01cedd581aa5  appearance-picker-purple.png
28128528116a29fe6bf7312b7c81bf2fade7a8813f845963127b760a54e1d1c7  avatar-picker.png
e98c43a67ae16a88ec967cdb3ec131ebb61b087f53c4f5d761af5c67fb0a31e9  avatar-predecoded.png
4360bdaaa645569c1a29cce9217211f349d6db1ad6d01a20b33cae3a7da17fe9  keyboard-Lock-picker.png
61971774df519c2c4c162ea37ef97707165bdaaaefe363dc9fcb07286a47923b  keyboard-Lock-selected.png
4360bdaaa645569c1a29cce9217211f349d6db1ad6d01a20b33cae3a7da17fe9  keyboard-Login-picker.png
61971774df519c2c4c162ea37ef97707165bdaaaefe363dc9fcb07286a47923b  keyboard-Login-selected.png
9dacb87c7b1ff9c12e257c8586f732d12395e0596270a863e581472414323d6d  live-clock-12h-tiny-next-minute.png
b82dc68f48d2ff18d913d9acb04b7a2ecc8d66ddc7f6ba9ca1d9fd471e78ac90  live-clock-12h-tiny.png
2c2519c9d894b14f9c12ab5b834daad54c915cec75c120aeae2a552d49d37d62  live-clock-24h-next-minute.png
3b5a98e4c5cb27389b20aadb6c26757f098c3fdd146251b07451bd12e9846c6c  live-clock-24h.png
da38b120d21fdada6d197b3ae5434bda10ca62f9465938ad20dd1290167fc0b7  localization-clock-ru.png
50aa709d69437638458466e3550331fa45907adb59414e1245460c8a7b124fc7  localization-login-en.png
50aa709d69437638458466e3550331fa45907adb59414e1245460c8a7b124fc7  localization-login-fallback.png
f89a6bca782a38ae6426a2f6316194e7beae0e001a93beddf7369b1b9a80005d  localization-login-ru.png
e75aedbca839682248e00485a91e8da400b545a830f91912f41157458563243c  localization-sessions-ru.png
49b91d6ed25e23d8a8b94289afd81049b018b93199e6240ed6c6887dac002546  localization-users-ru.png
34ab00415bcc3e289c02dc6f52d60093bdba5f211b8212af57edb9ec78c21b68  lock-clock-return.png
34ab00415bcc3e289c02dc6f52d60093bdba5f211b8212af57edb9ec78c21b68  lock-clock.png
bcacf3299cb86ddeb914317bfe2f9d3e0c882068d8fb657a96fa4628f76bf5e5  lock-dark.png
197e133e266077e81e8ae9055f5e57617c23f6886b4376b2e13178827bb41fc8  lock-disconnected.png
ec20cef7b1f9eb7fa6ba935d7adc9eaa36c857a3a11bdda8fd11b0fd9ace7603  lock-short.png
a1b67400c1aacf46a74050c55c9972eb042fbdab1f93f5529d23d60b319757ca  lock-tiny-scrolled.png
0ce778ae72c4e88e6cf30656f04c138ef9b9904644fd942033a11fa115372b13  lock-tiny.png
127f5d13af1469547672e90f7d35d703b0f90527e642ff4766e03b5299075eea  lock-verifying.png
4be5b12b223ea4935413999c21d9adadd4d066e494f1e4b7404ef5e91c9236d8  login-account-picker-selected.png
5350e02e45777be5614afa7fe2c536f1659705e400cbbcbb5e3fdf665e48bb20  login-account-picker-selection-moved.png
0bb8a9e939b21a8ef66e1beb0daaa4df64b98b58ac39b0fb27d8d1f811c1f63e  login-account-picker-tiny-scrolled.png
c2a9b86f25701c3125fd67362e917007f3027ceab944e970767bbf2350fef1fd  login-account-picker-tiny.png
a7687ccbcc30fea34519a47f4abca9cb50689f31a5015657de059395bf3e0770  login-account-picker.png
db1f60449315f13454877f78bf02967b61a120b702072af654bfbf76397f0290  login-clock.png
899093ae0fe723122ad5e600eaf646344f0a5561ba1428686b283a69a06eda6e  login-compact.png
c9e64072c001965b8b6a7043e8100ec364c761c2eeb11db5d3c314ea7c047d65  login-empty-sessions.png
a9573cce88a875f2b935b1fb55aec968a73fdebae1c126d59e473ad19a48aba4  login-handoff-pending.png
09262073b3423e1f69856730fe5f54a5865231642a46029829de6ce925b52bee  login-large-text.png
4ce2f28db57bf66ec1b1b27db36b648de0dab99b59257f90f02fcce353d7b0d7  login-light.png
34b66e35807badd23ac71b3600af069d61d669ab54cc92fbd7b2931480b1c59b  login-session-picker-selected.png
a867a0a5ee7d9668dc068450ddcda2f288acf0a3ee34421d7379bc47e9ce7f9a  login-session-picker-selection-moved.png
b3bdfef858ee54aa03f3150f419c306c3c58c533ea1cefcac64da25c2a7d1c36  login-session-picker.png
ff983293f2b33c27f4b8890add02a3561af72b60439bc30e23ce2ca75e900020  login-waiting.png
9af7ddaba1ba531cca921c8db240093726aa92861dbb8df22d22e61cec3359c8  motion-incoming-end.png
1fdce574382ea7479a124d1c9f27c63f6c6afefa1823aa35e7800616ffae284f  motion-incoming-middle.png
7f710a2c1f0cda7b344f2d24da644f97bb40acf64e1eb76d2ae161e2f860cf59  motion-incoming-start.png
34ab00415bcc3e289c02dc6f52d60093bdba5f211b8212af57edb9ec78c21b68  navigation-Lock-clock.png
5ccd6d5f7dd2f56bbaaba70ed5eea9c85684a5a50a117cb45b547ef819b93e3f  navigation-Lock-revealed.png
34ab00415bcc3e289c02dc6f52d60093bdba5f211b8212af57edb9ec78c21b68  navigation-Login-clock.png
5c8c0f104ecde60f8ba4270c213886f4965b2f27833921ae753b05b0b273ceac  navigation-Login-revealed.png
bf000d05bfc17e95a916df13d2eebb3b47700c0d5432db03f1c510562c7da291  navigation-login-selected.png
238e6fa2dfc504d0bf32151fdfbf99893d9cf64fcf7c907e859075d274046782  navigation-login-users.png
5458ab3c8881863829147e68e4645d6d22b563cfd30157730c1739b9c36be91a  picker-keyboard-back.png
1c2cfe068108c4994c86ed7935723af5acf6ddab69924d98326d2ac830a7485e  picker-keyboard-end.png
9d9241daaf06839a1be51d6c14c7a6b4715ce1a3bdbc962ebefc8d628c616705  surface-hidpi.png
00cc7002fa29eb4a836b1f0ba97fa21694ac5654665d483162c33a4368361245  surface-portrait.png
94b83434e6645a2b20721abc4b45ee4def6ba7fe424f953674e717cd2b7df516  surface-short-updated.png
69dff55053c3a1ae258abf9a69f5e2ae36576de521e94dbd876d4813edc260fe  surface-short.png
```

## Dependency-resolution policy update (2027-01-01)

The repository no longer tracks `Cargo.lock`. A fresh build resolves the
manifest locally and can retain its generated lock as an external build
receipt. Historical lock hashes above describe those earlier exact revisions,
not the current graph.

For the lockless checkout based on `d406c28`, Cargo 1.100.1 generated a local
lock (SHA-256
`71490c51854a0484b2f22813cbdf25ad8a132002ddaf7df87655f66e405b1208`);
the Toolkit Git dependency resolved to
`72ff3aef2aeddcdf82417314af0b2746384b4415` on main. The ordinary
`cargo test --locked` passed 14 tests, and
`cargo check --locked --features ui --all-targets` passed with ICU4C and
Fontconfig development files supplied from the Debian sysroot. No VM, Sway,
hardware or real authentication tests were executed.
