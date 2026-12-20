# Security Policy

ZeroConflict Translator sits between your clipboard, your keyboard and the internet, so security problems are taken seriously. Thank you for helping keep its users safe.

## Supported versions

| Version | Supported |
|---|---|
| 0.1.x (latest release) | ✅ |
| Older builds | ❌ Please update first |

## Reporting a vulnerability

**Please do not open a public issue for security problems.**

Report privately through GitHub instead:

1. Go to the **[Security tab](https://github.com/quantart61-ux/zeroconflict-translator/security)** of this repository.
2. Click **Report a vulnerability**.
3. Describe the problem, the version, and the steps to reproduce it. A short proof of concept helps a lot.

Only the maintainer can see the report. You can expect:

- an acknowledgement within **7 days**;
- an assessment and a plan for a fix within **30 days**;
- credit in the release notes when the fix ships, unless you prefer to stay anonymous.

Please give us a reasonable time to release a fix before you share details publicly.

## What counts as a security problem

Examples of what we want to hear about:

- **API keys:** a key leaking out of the DPAPI store, into logs, into settings files, or over the network to anyone but the provider it belongs to.
- **Text written to disk:** clipboard text, typed text or translations ending up anywhere on disk.
- **Clipboard privacy:** text that password managers mark as private, or that matches the sensitive-text filters (keys, tokens, card numbers), still being sent for translation.
- **Prompt injection:** translated text that makes the app do anything other than show a translation.
- **Script injection:** translated or copied text running as HTML or script in any app window.
- **Direct typing helper:**
  - the keyboard hook staying installed after Enter, Esc, a focus change, 30 s idle or an error;
  - keys being typed into the wrong window;
  - another process talking to the helper's named pipe.
- **Network:** any request without HTTPS or without certificate checks.
- **Installer and updates:** anything that lets another user or program replace or tamper with the app.

## Out of scope

- Bans or warnings from a game's anti-cheat. The app never injects into games, but *direct typing* uses a keyboard hook. Its risk is documented, and the feature is off by default.
- Problems inside a third-party translation service (Gemini, DeepL, OpenRouter and others). Report those to the service.
- Windows SmartScreen warnings caused by the installer not being code-signed yet.
- Attacks that already need administrator rights or full control of the user's Windows account.

## How the app is built to stay safe

A short summary is in the [README](README.md#privacy-and-safety). The full layer-by-layer review is in [`docs/AUDIT_2026-12-20.md`](docs/AUDIT_2026-12-20.md).
