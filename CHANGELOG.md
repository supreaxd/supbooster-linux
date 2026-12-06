# Changelog

## v1.5.5 (2026-12-06)
### Phone to PC transfer and drop scan
- **`accounts.import`:** paired phones can push their accounts to the PC with
  `full` scope. Steam session tokens, Guard secrets and game lists are adopted;
  accounts are matched by username, updated in place, and started immediately.
  Passwords are never transmitted; every import is audited.
- **Android 1.6.2** adds the matching **Export to PC** button beside
  **Import from PC**.
- **Active drop scan fixed:** the badges page is requested with the account's
  `steamLoginSecure` session, so the "card drops remaining" counter is visible
  again instead of silently returning 0 games.
- **Badge title parsing:** match the full `badge_title` class (not
  `badge_title_row`) and collapse `&nbsp;`/tab runs so drop rows show the real
  game name.

## v1.5.4 (2026-12-05)
### PC Connection
- **Account transfer (PC → phone):** new `accounts.transfer` method returns
  each account's Steam session token, Steam Guard secrets, profile fields and
  game list so the Android app's **Import from PC** action can add them.
  Accounts added by QR code (no password) work because the phone logs in with
  the same session token.
- Passwords are never exported. The method requires the `full` remote scope,
  the phone asks for confirmation, and each transfer is written to the audit log.

---

## v1.5.3 (2026-12-05)
### Mobile Connection (PC -> phone)
- **New `MOBILE` tab** in the sidebar: connect to the SupBoost Android app,
  pin its TLS certificate and mirror its status, 90 settings fields, accounts,
  logs and account import. Works over Wi-Fi, USB tethering, ADB forward and
  Tailscale.
- Pairing uses a six-digit one-time code; tokens are encrypted with the local
  ChaCha20-Poly1305 key. Settings patches are conflict-checked with
  `settings_rev` and secret fields stay masked.

### PC Connection server (phone -> PC)
- **Optional TLS server** so the Android app can control this PC. Enable it in
  **Settings -> PC Connection**; off by default and it only listens while
  enabled (port 8765 by default).
- Six-digit pairing code with countdown and rotation, paired-device trust and
  revoke, TLS fingerprint and LAN address display.
- Same 4-byte length + UTF-8 JSON protocol over TLS 1.2+ with SHA-256
  certificate pinning as the phone server. Status, accounts, settings, logs
  and start/stop/restart, health, inventory, market, trade and free-game
  actions are available.
- Firewall note: on most distributions allow inbound TCP on the configured
  port (`ufw allow 8765/tcp`, `firewall-cmd --add-port=8765/tcp`).

### Packaging
- Added `packaging/build-deb.sh` (`dist/supbooster_<version>_amd64.deb` plus a
  `.sha256`) with dependencies and desktop entry.
- GitHub Actions now builds, tests, packages a tarball and a `.deb`, and
  publishes them as release assets for `v*` tags.
- Settings schema labels, groups and enum options localized in EN/TR/RU.

---

## Linux port (based on v1.5.1)

### Platform
- Native Linux build (`supbooster`) using the existing egui/eframe UI.
- Replaced DPAPI with ChaCha20-Poly1305 and a `0600` key file.
- Replaced registry/Task Scheduler autostart with XDG desktop entries.
- Replaced `powercfg` night mode with `powerprofilesctl` plus restore state.
- Replaced `SetThreadExecutionState` with `systemd-inhibit`.
- Replaced Windows tray with StatusNotifierItem (`ksni`).
- Replaced Windows file dialogs with `zenity`/`kdialog`.
- Replaced MessageBox/balloon notifications with `notify-send`.
- Replaced Windows disk-free query with `statvfs`.
- HyperGlass now falls back to a solid themed surface.
- In-app `.exe` updater disabled on Linux.

### Packaging
- Added `packaging/install.sh`, `packaging/build-release.sh` and desktop entry.
- Added Ubuntu GitHub Actions build/test/package workflow.

---

## v1.5.1 (2026-12-02)
### New Features
- **Active Steam Market Listings Manager & Auto-Reprice (`My Listings`):** Inspect all currently listed Steam Market items, see live undercut status against current lowest market prices, cancel individual listings cleanly, or trigger 1-click **Auto-Reprice Undercut** (removes overpriced listings and re-lists them at fresh undercut pricing).
- **Auto-Friend Alts <-> Main:** Send outgoing friend requests from all QR-authenticated alt accounts to your Main account and automatically accept them on the Main account cleanly (`AddFriendAjax`), preventing Steam `Error 15` trade failures.
- **Live Changelogs Sync:** In-app Changelogs dialog now fetches the latest GitHub release notes and `CHANGELOG.md` directly and displays full scrollable history with a manual Refresh button.

### Fixes & Rate-Limit Hardening
- **Steam Inventory HTTP 429 / 401 Protection:** Added global `/inventory/` rate gate (`2,800 ms` minimum spacing between requests), authenticated session cookie resolution when available, automatic HTTP 401 web session refresh, `18s / 36s` 429 exponential backoff, `3,100 ms` `priceoverview` pacing, and `12s` startup stagger default.

---

## v1.5.0
- Added Chunked Trade Offer Consolidation with jitter + 429/401 backoff & Telegram summary.
- Added Persistent Item Locking (Blacklist & Whitelist rules) across Trade, Inventory, Duplicate Catcher, and Smart Auto-Sell.
- Added Duplicate Item Catcher (`keep_min_copies`) and Badge Sets & Steam Gems Advisor.
- Added Sell at Highest Buy Order, Multi-Currency display (`USD/TRY/EUR/RUB/GBP`), Discovery Queue auto-completer, Proxy Pool Failover, Startup Staggered Inventory Sync, Persistent & Filterable Logs, Live API 429 Health Monitor, Telegram `/prices` `/locks` `/consolidate` `/acceptgifts`, and HyperGlass Soft-Shadow UI.
