# SPDX-FileCopyrightText: 2024 - 2026 staticdatagen contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT

Output .github/demo.gif

Set Shell "bash"
Set FontSize 14
Set Width 1000
Set Height 520
Set Padding 20
Set Theme "Catppuccin Mocha"
Set TypingSpeed 35ms
Set Framerate 15

Hide
Type "RUSTC_WRAPPER= cargo build --example static_site_example -q && export PS1='$ ' && clear"
Enter
Sleep 2s
Show

Type "RUSTC_WRAPPER= cargo run --example static_site_example -q"
Enter
Sleep 2500ms

Type "ls -1 target/static_site_example/site"
Enter
Sleep 3s
