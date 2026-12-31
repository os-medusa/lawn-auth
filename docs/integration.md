# Source review and integration boundary

Reviewed source: `os-medusa/lawn-compositor`,
`965ec96cc9278b8afa682c6fb22920541713675d`,
tree `b9f9157934427aa5cca79b7ea1b384f7ab46cfd1`.
The review is read-only. No compositor code, session configuration, or
system policy has been changed. No actual authentication was attempted.

## What exists

| Source | Responsibility | Decision |
| --- | --- | --- |
| `src/auth/auth_view.rs`, `auth_view/grid.rs`, `auth_view/password_field.rs` | Presentation snapshots, clock, account grid and field policy | UI behavior reference only |
| `src/auth/auth_ui.rs`, `auth_status.rs` | Output selection and status placement | Output placement remains host-owned; UI responds to logical surface size |
| `src/auth/login_accounts.rs`, `login_sessions.rs` | Account/session metadata | Host provides bounded metadata; no greeter home-directory crawl |
| `src/auth/auth_controller.rs`, `auth_backend.rs`, `greetd_backend.rs`, `pam_backend.rs`, `secret.rs` | Backend, conversation, secret lifecycle | Remain with existing authority; do not copy PAM or greetd implementation |
| `src/auth/runtime.rs::attach_login/attach_lock` | Native scene, trusted input and backend ownership | No external view can take the trusted role on this baseline |
| `src/session/session_controller.rs` / `session_state.rs` | Secure presentation and session state | Only the compositor owns transitions; UI never reports authentication success |
| `src/session/secure_container.rs` | Secure shield, output wallpaper, animation | Retain one compositor-owned background; no duplicate GPU wallpaper reader |
| `src/core/session_runtime.rs::attach_native_auth`, `listen_and_start` path | Startup, native auth | Login deliberately stops before listening for ordinary app clients (around lines 521–529) |

A second live greetd client would compete with the native greeter. Lock has
no reviewed externally usable auth presentation role. Ordinary Wayland
windows, layer surfaces, ScreenSaver requests, and test fixtures do not
provide that role. There is no verified path for external UI on this commit.

The baseline pins GPUI Fast 0.1.24 and Toolkit revision
`6e6d8d84eb244cd2f2b67abc627f556a378a10b1`. Lawn Auth uses the established
Toolkit main workflow; the current exact pin `85f7dcd1fc710a57471da3f6140fc446ff237be4`
is tested for isolated GPUI rendering. This is not a claim of binary/protocol
compatibility with the compositor's embedded UI.

## Future external contract (proposal, requires separate approval)

1. Compositor supervises exactly one authenticated presentation instance in
   each appropriate environment; Login remains isolated from a user session.
2. Host supplies an approved, lifetime-bound presentation surface and
   logical output configuration, routes only appropriate input, and controls
   what becomes visible. Multi-output hotplug, scaling, and resize remain
   host-owned. The existing native secure path remains the fallback.
3. The host chooses an ambient clock screen or the conversation screen.
   A reveal gesture requests only the latter; it never authenticates or
   forwards the reveal key as the first credential character. Return to the
   clock retires the visible credential editor and does not unlock. The same
   compositor-owned background stays in place through both states.
   Login choice presentation receives bounded host-provided user/session
   labels and the currently selected row. It must not enumerate or execute
   desktop entries, derive system account identities from labels, or assume
   a default Lawn session. The host validates and owns any future choice
   requests; Lock and Clock receive no account/session choice lists. Both
   modes may receive display-only keyboard layout choices; Clock receives none.
   Existing authority supplies prompt and display state; the external view
   provides only interaction requests specific to that conversation. Secure
   credential handling requires an independently reviewed channel and editor;
   this stage implements neither. No UI success/permission assertion is
   accepted as an auth verdict.
4. Host observes readiness, rendering and liveness; disconnect or loss of
   presentation never changes the blocked state. Cancel/retire pending work
   when replacing the UI; a new view reads a fresh presentation state.
5. Host retains existing scene/background, animation and physical output
   commitment. A transition or future video wallpaper must not depend on
   duplicate fullscreen textures in the view.
6. Login uses the existing greetd ownership and session selection path;
   the real authority remains responsible for session start. Lock never
   starts a new session; existing PAM verification and compositor
   ownership remain authoritative. Fingerprint support is not qualified on this baseline and must be reviewed separately.

The transport mechanism, lifecycle, trusted surface role, secure editor and
failure semantics need agreement and review before implementing a production
adapter. This document does not propose weakening an existing gate.

## Acceptance matrix

| Check | Stage 1 | Before enabling production |
| --- | --- | --- |
| Shared Login/Lock view, scaled/compact layouts | Headless GPUI fixture | Real dedicated host surface, physical monitors/hotplug |
| Waiting, prompt, failure, handoff-pending | Display-only model tests | Actual authority-driven transitions, UI can't assert success |
| No secret collection/logging | Fixture has no active editor | Review credential handling and clear/cancel/disconnect |
| Crashed/replaced UI | Production modes refuse launch | Keep secure shield and existing native fallback; verify actual restart |
| Greeter and Lock | Not integrated | Separate isolated VM checks against real greetd/PAM, failure, disconnect and restart |
| Background and handover | No background loading by view | Validate compositor-owned wallpaper and frame continuity on hardware |

No external repository or live auth environment is modified during this stage.

## greetd reference

The installed greetd protocol manual
([greetd-ipc(7)](https://manpages.debian.org/trixie/greetd/greetd-ipc.7.en.html))
defines iterative authentication prompts/results and session creation,
cancellation, and handoff. The greeter's IPC connection belongs to its
managed environment; no assumption is made about the number or kind of
prompts. The existing compositor backend already handles that conversation.
Stage 1 does not open the socket or implement a second PAM/greetd client.

## Missing compositor-side functionality (inventory only)

The following gaps were confirmed against the pinned compositor above.
This is a checklist for later agreement, not an IPC specification or request
to change other repositories. Development in this repository can continue
independently with the isolated UI.

- [ ] A dedicated, supervised external Auth presentation role for Login and
  Lock. `attach_native_auth` owns the current native path; `listen_and_start`
  intentionally does not open normal application listeners in Login.
- [ ] A protected, host-owned surface lifecycle and input/focus route across
  output layout, resize, scale, hotplug, and the first physically presented
  protected frame. Retain the existing `SessionController` gates and shield.
- [ ] Native owner delivery of public display state (clock, prompt, error,
  waiting, account/session labels, active selection, keyboard layout) and
  validation of non-secret navigation requests. The UI does not resolve
  system identities or execute session entries.
- [ ] An independently reviewed credential conversation/editor boundary
  preserving the native greetd/PAM owner, cancellation and secure handling
  of all prompt types. No active editor or credential collection exists in
  this repository yet.
- [ ] Shared wallpaper/appearance and frame handover: the scene and its
  textures stay compositor-owned; the Auth view is transparent. Per-user
  appearance before login requires the separately agreed shared source.
- [ ] UI-child exit/replacement must preserve the shield and existing
  authentication owner; cancel stale pending UI work and re-present safely.
  Distinguish this from compositor worker replacement: the reviewed
  `src/bin/lawn-session.rs` reaps the old worker before recovery and
  `src/core/session_runtime.rs` initializes recovery Locked. Greeter loss is
  a separate lifecycle. Require isolated VM/hardware validation of these
  behaviors before enabling either production mode.

The app-local navigation event and display revision used in UI tests are not
an approved wire format, lease, or security token. There is no external
publisher, listener, or transport, and the host may reject any request.

Tracked upstream: [lawn-compositor #8](https://github.com/os-medusa/lawn-compositor/issues/8), with individual requirements and acceptance scenarios for
[lifecycle/restart #9](https://github.com/os-medusa/lawn-compositor/issues/9),
[output/input #10](https://github.com/os-medusa/lawn-compositor/issues/10),
[snapshots #11](https://github.com/os-medusa/lawn-compositor/issues/11),
[credential conversation #12](https://github.com/os-medusa/lawn-compositor/issues/12),
and [shared background/Appearance #13](https://github.com/os-medusa/lawn-compositor/issues/13).
The external role/transport is still unimplemented. An Auth host can invalidate
the local snapshot revision explicitly when its underlying identity or
conversation changes without changing any visible labels. This is not a
transport authorization token; authoritative generation validation is still
required on the host.

## Cross-project coordination — 2026-12-31

Rechecked against compositor main
[`384f249`](https://github.com/os-medusa/lawn-compositor/commit/384f24991a75d17f6428cd6e7796ddfe544499a7).
The protected external presenter remains unavailable. The existing native
Auth and separate Login environment remain authoritative. Track implementation
and verification through existing compositor issues, not a second UI protocol:

- [#8 coordination](https://github.com/os-medusa/lawn-compositor/issues/8#issuecomment-8254777104):
  #9 lifecycle with #14/#21, #10 output with #15/#16, #11 display
  snapshots with #14, and #13 appearance with #23 where primitives overlap.
  The existing credential owner is separate (#12).
- [#15 geometry review](https://github.com/os-medusa/lawn-compositor/issues/15#issuecomment-8254792998):
  existing DisplayConfig1 output identity, bounds and scale are reusable for
  ordinary display configuration; the native reserved work area needs a coherent
  revision/lifetime across output changes. Standard presentation feedback is
  not proof of protected Auth readiness. Do not use it as an authorization gate.
- [#13 Appearance review](https://github.com/os-medusa/lawn-compositor/issues/13#issuecomment-8254834033):
  the compositor already shares its native background loading path, but the
  single per-account source before login is not wired; the Panel-only appearance
  protocol does not supply it. Auth consumes Toolkit Theme tokens without
  owning backgrounds or a second preference store.

These are source-review conclusions, not qualification of an external host.
