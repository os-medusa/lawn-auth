# Lawn Auth

Shared Login/Lock presentation for Lawn, in Rust. The compositor owns secure presentation, input, background and session transitions; greetd/PAM remain authentication authorities.

Review baseline: [lawn-compositor 965ec96](https://github.com/os-medusa/lawn-compositor/commit/965ec96cc9278b8afa682c6fb22920541713675d). Login is native and the greeter does not expose an ordinary application Wayland connection; Lock has no supported external authentication role on this baseline. External integration requires a separately reviewed secure presentation contract. No ordinary window may replace the compositor's lock screen.

Stage 1: isolated Toolkit presentation and tests. Production login/unlock is not implemented or qualified. No changes to other repositories.
