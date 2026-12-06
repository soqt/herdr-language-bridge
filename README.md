<img src="assets/brand/icon.svg" alt="" width="112" align="right">

# Herdr Language Bridge

English · [简体中文](README.zh-CN.md)

Talk to the LLM CLIs running in [Herdr](https://herdr.dev) in Chinese. A separate Codex translation job turns your Chinese into English, sends it to the terminal you picked, then translates that turn's reply back into Chinese. The sidebar mirrors Herdr's machines and spaces. Each tab is bound to one terminal, and tabs can be split side by side or stacked, so several conversations run on one screen, each with its own model and effort.

A native app for macOS and Windows, written in Rust with [GPUI](https://gpui.rs) and [gpui-component](https://github.com/longbridge/gpui-kit). Formerly “中文桥 · Herdr ZH Bridge”.

**0.8 is a preview.** It is a rewrite of the Python/Tk app (0.7, kept in git history) as a single native executable, with no Python needed. On macOS it has been built, tested, rendered offscreen and run read-only against a real `hc`, Herdr layout and Codex model catalog. The Windows build compiles and passes the automated tests in CI but has not yet been checked on a real Windows PC. This is an independent community project.

## Download

Get the latest version from **[Releases](https://github.com/soqt/herdr-language-bridge/releases/latest)**:

| Platform | File | What it is |
| --- | --- | --- |
| macOS, Apple silicon | `Herdr-Language-Bridge-<version>-macos-arm64.dmg` | The app. Open the disk image and drag it to Applications. |
| Windows, x64 | `Herdr-Language-Bridge-<version>-windows-x64.exe` | The app, as one portable executable. |
| Either | `Herdr-Language-Bridge-<version>-<platform>-herdr-mod.zip` | The app plus Herdr's sidebar launcher and the install and update scripts. See [Herdr sidebar launcher](#herdr-sidebar-launcher-optional). |

`SHA256SUMS.txt` in each release lists the files' checksums. Intel Macs have no download; [build from source](#build-from-source).

The DMG and the EXE are the whole app: open it and it finds Herdr's spaces and terminals itself. The only thing they leave out is the launcher button inside Herdr's sidebar, which comes with the `-herdr-mod.zip` package.

### Opening it the first time on macOS

The app has an ad-hoc signature but is not notarized by Apple (that needs a paid Developer ID), so macOS stops it the first time:

1. Open **Herdr Language Bridge** from Applications. When macOS says it cannot verify the app, click **Done**.
2. Open **System Settings → Privacy & Security**, scroll to the message about Herdr Language Bridge and click **Open Anyway**, then confirm.

Or remove the quarantine flag in Terminal, then open the app normally:

```sh
xattr -dr com.apple.quarantine "/Applications/Herdr Language Bridge.app"
```

### Opening it the first time on Windows

The executable is not code-signed, so SmartScreen may say “Windows protected your PC”: click **More info → Run anyway**. Keep the `.exe` somewhere permanent, such as `%LOCALAPPDATA%\Programs`, and pin it to Start or the taskbar if you like. Settings are stored in `%APPDATA%\HerdrBridge`, not next to the executable, so replacing the file with a newer version keeps them.

## Requirements

- The [Codex CLI](https://github.com/openai/codex), installed and signed in. It is the translator.
- Herdr, running, with `hc` available. Target terminals do not need to report their Herdr status.

When started from Finder or the Start menu, the app looks for `hc`, `codex` and `herdr-app` on the PATH and also in `~/.local/bin`, `~/.cargo/bin`, `/opt/homebrew/bin` and `/usr/local/bin` (on Windows, `%LOCALAPPDATA%/Programs/herdr-app`, `%APPDATA%/npm` and similar), and adds those folders to the PATH of the programs it runs. You can also set full paths in Settings.

## Herdr sidebar launcher (optional)

The launcher is a Herdr mod: a panel in Herdr's sidebar with an **Open Language Bridge** button that opens the app on the focused terminal. It runs its own copy of the program, kept in the mod's folder. Download the `-herdr-mod.zip` for your platform and unzip it.

### macOS

The zip's files carry the download quarantine too, so clear it first, then run the installer:

```sh
cd ~/Downloads/Herdr-Language-Bridge-<version>-macos-arm64-herdr-mod
xattr -dr com.apple.quarantine .
sh install-macos.command
```

The installer creates `~/Applications/Herdr Language Bridge.app` and opens it. When it finds Herdr's configuration folder, it runs `herdr-app check` and, if that passes, installs the launcher in `~/.config/herdr-app/mods/zh-bridge`. Running it again updates both. The replaced app and launcher are moved to `~/Library/Application Support/HerdrBridge/backups`, as is `HerdrBridge.app` from before the rename. An unrelated app with the same name is never overwritten. With this package you do not need the DMG as well.

### Windows

In PowerShell, in the unzipped folder:

```powershell
.\install.ps1
```

The installer runs Herdr's mod check, and if it passes, installs the program and the launcher in `mods/zh-bridge` and adds a Start menu entry. If it cannot find things itself, pass `-HerdrHome` (Herdr's configuration folder), `-HerdrExe` (the path to `herdr-app.exe`) or `-Binary` (the path to the program).

To update an installed copy, use the newer package:

```powershell
.\update.ps1
```

It first checks the new program starts, then moves the old program (and 0.7's Python modules) to a backup folder, copies the new version in and opens it. Herdr does not need a restart, and the old window may stay open. A Start menu entry from before the rename, “Herdr ZH Bridge”, becomes “Herdr Language Bridge”.

## Build from source

You need [Rust](https://rustup.rs). The repository's `rust-toolchain.toml` pins Rust 1.99.1, which rustup installs on first use without changing your default.

- macOS: Xcode or the Command Line Tools.
- Windows: Visual Studio Build Tools with “Desktop development with C++” (MSVC and the Windows SDK). Release builds compile shaders with the SDK's `fxc.exe`. If it is not found, point `GPUI_FXC_PATH` at it.

```sh
git clone https://github.com/soqt/herdr-language-bridge.git
cd herdr-language-bridge
cargo run --release
```

`cargo run --release -- --preview` opens a demo that calls no CLI. `--target <terminal address>` opens, or focuses, the tab bound to that terminal. The installers above also work from a source checkout: they run `cargo build --release` first.

## Using it

1. Click **+** beside a space in the sidebar, or click a terminal listed under a space that has no conversations yet, and pick the target terminal in that space.
2. Each tab is bound to one target. Above the input, choose the translation model and effort, type in Chinese, and press **Return** or click **Send**. **⇧↩** (**Shift+Enter** on Windows) starts a new line. The input clears at once, so you can type the next message without waiting for the reply.
3. Each conversation has two background jobs, one sending and one tracking replies. You can keep sending while a reply is pending: messages arrive in order, and each reply is translated into the log of its own turn. Tracking never delays a send, and several conversations work at the same time. Switching tabs does not stop anything. A tab that finished in the background shows **New reply**; one with a problem shows **Needs attention**.
4. Drag a tab to the edge of the content area to split, as many times as you like, in columns or rows. Drag it onto another pane's tab bar to merge it back as an ordinary tab. Conversations, drafts and running jobs are kept.
5. Each turn has an **activity log**, open by default, with the English that was sent, the terminal's raw text (last 80 lines), the extracted answer and any errors. Click its title to fold it; it opens at the newest entry again. When a turn finishes, the Chinese reply appears directly, without a separate success notice.

The **↻** beside the effort reloads the model list, even while jobs are running. Model, effort and the paths in Settings can change at any time; a queued job keeps the settings it was queued with. The **⋯** menu by the input has: choose terminal (re-reads the terminal list), translate the latest answer, translate the input only, retry the translation, and stop tracking. Paths and text size are in **⋯ → Settings** on the tab bar, or ⌘, (Ctrl+, on Windows).

Choosing a terminal that already has a tab jumps to that tab, switching space if needed. Choosing another terminal for a conversation that is already bound opens a new tab in the same pane, so two terminals' histories never mix. Within a window, a terminal can be bound to only one tab across all spaces.

Shortcuts: ⌘⇧T / Ctrl+Shift+T new conversation, Ctrl+Tab next tab in the space, ⌘⇧W / Ctrl+Shift+W close the tab, ⌘1–⌘9 / Ctrl+1–9 switch space, ⌘B / Ctrl+B fold or unfold the space list, Return (or ⌘↩ / Ctrl+Enter) send, ⇧↩ / Shift+Enter new line, Esc cancel a drag. On macOS the menu bar's 会话 (Session) menu has the conversation and sidebar commands.

A tab that is sending or still has replies to translate cannot be closed, and neither can “close all conversations” in its space. To give up, use **⋯ → Stop tracking**, which releases every pending turn; it does not stop the task in the target terminal. Closing the last conversation in a space makes the space list its terminals again. One tab failing does not stop the others from sending, and one message failing to translate does not pause reply tracking in its tab.

## The interface

The interface itself is in Chinese.

- On macOS the window has no title bar: the traffic-light buttons sit at the top of the sidebar, beside the app's mark and the fold button. In full screen, and on Windows, the name shows beside the mark. Drag the top of the sidebar or empty space in a tab bar to move the window; double-click to zoom. Windows keeps the system title bar.
- The space list follows Herdr's windows (`herdr-app ls`, read at launch and about every 4 seconds after). It is grouped by machine (this Mac or PC, then each remote machine), in Herdr's order and with Herdr's names, and follows spaces created, renamed or closed in Herdr. Click a machine's heading to fold its group; folding is saved. `hc` terminals outside any Herdr window are listed under 其他 (Other).
- A conversation lives in the Herdr space of its terminal, and moves with the terminal when the terminal moves to another space in Herdr. A space's **+** starts a conversation there and lists only that space's terminals. The status dot at the right of a space row sums up its conversations (needs attention > working > waiting > new reply > offline). A space with no conversations lists its terminals directly; click one to start.
- ⌘1–⌘9 / Ctrl+1–9 switch to the first nine spaces. Right-click a space row to start a conversation or close all of the space's conversations. A space closed in Herdr that still has conversations stays, greyed, until they are closed. If Herdr's windows cannot be read for a while, the list keeps its last state and the foot of the sidebar says so.
- The panel button at the top of the sidebar, or ⌘B / Ctrl+B, folds the list into a narrow rail of initials and status dots, giving splits more width; this is saved. Switching space returns to the conversation last focused there. Sending and tracking carry on in background spaces.
- The tab bar's **+** follows the last tab and starts a conversation in that pane. The space's conversation list, splitting and Settings are in the **⋯** menu at the right of the tab bar, or on right-click. **Settings** is also at the foot of the space list.
- Scroll buttons appear only when the tabs overflow; the mouse wheel works too. Dragging to the edge of a tab bar scrolls it. A tab's close button is disabled while it is sending or waiting for a reply.
- Panes in a space can be split left, right, up or down, any number of times, to show several terminals' conversations on one screen. Drag a tab to the left, right, top or bottom edge of a pane's content, and release when the preview shows to split on that side. Drop it in the middle to move it into that pane, or on a tab bar to merge or reorder. A pane too small to split (less than 2 × 300 wide or 2 × 260 high, in logical units) refuses. Esc, or releasing outside the window, cancels. Empty panes close themselves, and splitting never changes the window size. Drag a divider to resize; double-click it to share the space equally.
- The tab bar's **⋯** menu can open a new conversation split to the right or below; a tab's right-click menu can split it right or down, or close it.
- Neutral dark grey, thin borders, a compact input card. Buttons, menu items, tabs and list rows show clear hover and pressed states.
- A turn's activity log opens at a fixed height. New entries scroll inside it, with a scrollbar always shown, and it never grows the conversation. It follows the newest entry while you are at the bottom and holds still while you read further up. The wheel scrolls the log first, then the conversation once the log reaches its top or bottom.
- Entries over 80 lines, such as terminal snapshots, show their title and last 80 lines and say how many were left out; the full history stays in the terminal. Conversations and logs are selectable for copying. Long text is laid out in chunks, so selecting and long conversations stay smooth.
- Above the input sit **Model → Effort → ↻** on the left and the menu on the right, all the same height. The model box is at most 224 logical units wide and shrinks in narrow panes. Pick a model from the list or type its ID; hover to see a full ID. Models with the same name are told apart by ID.
- The input works with the system's Chinese input methods. While a candidate is being composed, Return only confirms it and does not send.

## Settings and upgrades

Settings are stored in `%APPDATA%/HerdrBridge` on Windows and `~/Library/Application Support/HerdrBridge` on macOS; `HERDR_BRIDGE_HOME` points elsewhere. The rename kept the program's file name `herdr-zh-bridge`, the launcher folder `mods/zh-bridge`, the settings folder and `HERDR_BRIDGE_HOME`, so existing installs update in place.

The file is `preferences.json`, version 9. It keeps the Herdr spaces last seen (shown at once at launch and updated when Herdr is read), the current space, folded machines, whether the space list is folded, each space's split tree and ratios, and each tab's terminal, model, effort and text size. Files of version 7, and version 8 (early 0.8 with its own spaces), are merged into one space; once Herdr's layout is read, conversations move to their terminals' spaces and empty unbound conversations are dropped. The tab list is still also written in the version 7 form, so going back to 0.7 keeps terminal bindings (though not spaces or splits). Drafts, conversation text and credentials are never saved. A restart restores bindings but does not resume sending or tracking. Without a settings file, the old `.preferences.json` beside the program is read and left in place.

## Translation and reply extraction

Chinese input → separate Codex translation job B → `hc send` pastes the English and submits it to the existing terminal A → wait for the turn to finish → B marks the line numbers of the final answer in A's raw text → the app checks the question and the answer's position locally → B translates the answer into Chinese.

- A is always the existing session. No new A is started, and the question is never passed through A's launch arguments. B runs `codex exec --ephemeral --sandbox read-only` with this machine's Codex sign-in and settings. Arguments go to the program directly, never through a shell.
- The model list comes from the Codex app-server's `model/list`. Effort choices are the chosen model's `supportedReasoningEfforts`; before the list is read, common values are offered and Codex confirms them on use. “默认” (Default) leaves your Codex setting alone.
- Model and effort are per conversation and apply to translating into English, extracting the answer and translating into Chinese. Each job uses the model it was queued with; later changes and list reloads affect only later jobs.
- The input clears when you send. If translating or the pre-send checks fail and the input is still empty, your text is put back. If it is unknown whether the send went through, the text is not put back, to avoid sending twice; the turn stays in the tracking queue until you “retry the translation” or “stop tracking”.
- Only an answer whose position checks out is translated. When the turn's answer cannot be confirmed, tracking pauses rather than falling back to translating the whole screen. You can copy the answer from the terminal into the input and choose “translate the input only”.

## Limitations

- Sending never checks the target's status. When a target reports Herdr status (OSC 7501), idle / done marks the end of a turn. When it does not, three identical reads of the visible screen in a row count as done, so an answer that pauses for long may be translated early; use “translate the latest answer” in the ⋯ menu to catch up. The terminal Language Bridge itself runs in never appears in the terminal list and cannot be a target.
- What happens to a message sent before the previous turn finished (queued or interrupting) is up to the target program. A target that reports no status and works through several messages only settles once all are done; the replies are then translated in turn.
- Finding the answer still relies on terminal text and the model's judgement; the app does not subscribe to Codex, Claude or Grok's structured session events. The position check is not proof the answer is right, and a question that scrolled away or was cut off may need a manual translation.
- Each conversation calls Codex on its own, so time and quota grow with the number of jobs. A turn usually takes two translations and one extraction.
- Duplicate targets are detected within one window. Do not control one target from several separate Language Bridge processes at once.
- Windows still needs checking on real hardware: the build, high DPI, moving between monitors, Chinese input methods and the install scripts. On macOS, real Chinese input-method composition also needs confirming on a desktop.
- Attachments and images are not supported. Closing the window stops further tracking; tasks already sent to a terminal are not withdrawn.

## Code layout and tests

- `src/core/`: the engine, free of UI. `herdr.rs` (the `hc` adapter and identity checks), `session.rs` (send, wait, extract, translate back; the pending-reply queue shared by sending and tracking), `replies.rs` (answer position checks), `translator.rs` (Codex translation jobs), `catalog.rs` (terminal hierarchy and model catalog), `prefs.rs`, `platform.rs`, `process.rs`.
- `src/ui/`: the GPUI interface. `workspace.rs` (the space list synced with Herdr, tabs, splits, dragging, window drag areas, shortcuts, saving settings), `conversation.rs` (one terminal's conversation, log, input card, and its send and track jobs), `picker.rs` (terminal picker), `settings.rs`, `layout.rs` and `models.rs` (the unit-tested split tree and model state), `theme.rs`.
- `mod/`: the Herdr sidebar launcher, which starts the program in its own folder.
- `assets/brand/`: the app icon. `icon.svg` (with `icon-small.svg` below 32 px) is the source and `mark.svg` is the sidebar's mark. `AppIcon.icns` goes into the macOS app bundle and is also set as the Dock icon at run time, since the launcher runs the bare executable. `build.rs` embeds `app.ico` in the Windows program. `cargo run --example app_icon` regenerates both from the SVGs.
- `install-macos.command`, `install.ps1`, `update.ps1`: install and update. `test-installer.ps1` checks the Windows scripts. `scripts/package-macos.sh` builds the app bundle and the DMG.

```sh
cargo test                       # engine, split and UI tests (headless test platform)
cargo run -- --smoke-test        # build the whole workspace, then quit
cargo run --example screenshot   # macOS: render each UI state offscreen to /tmp/herdr-zh-bridge-shots
cargo run --example app_icon     # macOS: regenerate the .icns and .ico from assets/brand
```

The tests cover: sending regardless of target status, settled-screen detection for targets without status, no resend when a send's result is unknown, detecting a different program in the terminal, checking the turn's answer, passing model and effort through, the paged model-catalog protocol, the terminal hierarchy, settings migration and privacy. UI tests drive real components with simulated mouse drags: splitting (sideways and stacked), merging, reordering and cancelling; dragging a divider and resetting it with a double-click; refusing to split a pane without room; switching spaces and remembering focus; placing conversations in their Herdr space and moving them with their terminal; empty spaces listing their terminals and a space's + offering only its own; folding machines and Herdr renames; spaces closed in Herdr staying until their conversations close; folding the space list; busy spaces refusing “close all”; v7 / v8 settings migration; and concurrent sends finishing in reverse, separate replies and drafts, duplicate targets, offline terminals, and no closing while running. Simulated-protocol tests do not replace checking with real terminals.

## Releasing

1. Set the new version in `Cargo.toml`, build once to update `Cargo.lock`, and commit.
2. Tag and push: `git tag v0.8.1 && git push origin v0.8.1`.
3. CI runs the checks on macOS and Windows, builds the DMG, the EXE and both `-herdr-mod.zip` packages, and drafts a GitHub release with them and `SHA256SUMS.txt`. It fails if the tag does not match `Cargo.toml`.
4. Check the draft, edit its notes, and publish it.

Every CI run also uploads the same files as workflow artifacts, so a pull request's packages can be tried before tagging.

## License

[MIT License](LICENSE) · Copyright (c) 2026 Yvmeng Wang.

References:
- https://herdr.dev/core/
- https://github.com/herdrdev/herdr-core/blob/master/docs/commands.md
- https://github.com/herdrdev/herdr-app/blob/master/defaults/AGENTS.md
- https://learn.chatgpt.com/docs/app-server
- https://learn.chatgpt.com/docs/non-interactive-mode
- https://learn.chatgpt.com/docs/developer-settings
- https://gpui.rs
- https://github.com/longbridge/gpui-kit
