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
