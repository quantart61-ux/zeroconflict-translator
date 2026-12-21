# DESIGN.md — Dark Glass Minimalist Design System

## Design Direction
Inspired by modern developer/gamer tools (Discord, Raycast, Linear): quiet, sharp, high-contrast, readable in half a second mid-match, zero visual clutter.

### Explicit Anti-Patterns (STRICTLY FORBIDDEN)
- NO neon purple/pink/cyan RGB gamer gradients or glowing borders.
- NO unstyled native OS checkboxes, radio buttons, scrollbars, or default browser alerts.
- NO heavy real-time backdrop blur / acrylic / mica shaders on overlays (avoid FPS drops in games). Use clean translucent dark fills + crisp 1px hairline borders instead.
- NO full-screen main window or Taskbar clutter on normal startup.
- NO pure black `#000000` backgrounds (too harsh) or pure white `#FFFFFF` body text.

## Color Tokens
Define these as CSS custom properties in `src/styles/tokens.css`:

| Token | Value | Usage |
|---|---|---|
| `--bg-app` | `#0F1117` | Settings window canvas |
| `--bg-surface` | `#161922` | Cards, panels, sidebar active area, Quick-Input base |
| `--bg-surface-elevated` | `#1D212D` | Hover states, dropdown menus, pill backgrounds |
| `--bg-toast` | `rgba(22, 25, 34, 0.88)` | Translation Toast fill (high contrast over bright game scenes) |
| `--bg-quick-input` | `rgba(15, 17, 23, 0.94)` | Quick-Input Bar fill |
| `--border-subtle` | `rgba(255, 255, 255, 0.08)` | Hairline `1px` borders (signature crisp look) |
| `--border-strong` | `rgba(255, 255, 255, 0.16)` | Active/hover card border |
| `--text-primary` | `#F3F4F6` | Main translated output, headings, input text |
| `--text-secondary` | `#9CA3AF` | Language badges (`ZH → VI`), hints, descriptions |
| `--text-muted` | `#6B7280` | Disabled labels, keyboard shortcut caps |
| `--accent` | `#38BDF8` | Single accent color (calm sky slate): active toggle, focused input ring, primary CTA, active status dot |
| `--accent-soft` | `rgba(56, 189, 248, 0.14)` | Selected sidebar item / active pill tint |
| `--success` | `#34D399` | Copied checkmark, active tray status indicator |
| `--warning` | `#FBBF24` | Unconfigured API key banner, opt-in Safe Mode warning |
| `--danger` | `#F87171` | Error toast accent, delete/clear key actions |

## Typography (Vietnamese + CJK + Korean Safe)
Never rely on a single Latin font that breaks Vietnamese stacked diacritics (`ễ, ự, ẵ, ợ`) or turns Chinese/Korean into missing-glyph boxes.

```css
--font-sans: "Segoe UI Variable", "Segoe UI", "Inter", "Microsoft YaHei UI", "Microsoft JhengHei", "Malgun Gothic", "Yu Gothic UI", "Meiryo", "Leelawadee UI", sans-serif;
--font-mono: "Cascadia Code", "JetBrains Mono", "Consolas", monospace;
```

- **Line height:** `1.45` minimum on all body text and translated outputs (prevents Vietnamese diacritic clipping).
- **Toast text:** `14px`–`16px` (user-configurable via Settings slider), weight `500`, subtle text shadow `0 1px 2px rgba(0, 0, 0, 0.65)` so text stays crisp even over bright snow/flash scenes.
- **Language badge (`ZH → VI`):** `11px`, weight `600`, letter-spacing `0.03em`, uppercase, inside pill container.
- **Keycap badges (`Ctrl` `Alt` `T`):** `--font-mono`, `11px`, `1px solid var(--border-strong)`, background `--bg-surface-elevated`, radius `5px`.
- **Settings headings:** `18px` page title (`600`), `13px` section headers (`600`), `13px` body (`400`), `12px` helper text (`--text-secondary`).

## Spacing, Sizing & Radii
- **Grid:** All paddings, gaps, and margins MUST be multiples of `4px` (`4, 8, 12, 16, 20, 24, 32`).
- **Radii:**
  - Toast card: `12px`
  - Quick-Input bar & Settings cards: `12px`
  - Inputs, buttons, selects: `8px`
  - Pills / language badges / toggle tracks: `999px`
- **Elevation:** Flat-dark approach. Rely on `1px solid var(--border-subtle)` + restrained drop shadow (`0 12px 32px rgba(0, 0, 0, 0.45)`) only on floating windows (Toast & Quick-Input).

## Icons & Visual Craft
- Use **Lucide React** exclusively for consistent `1.5px` stroke-width minimalist icons (`16px` in buttons/menus, `14px` inline badges, `18px` sidebar nav).
- System Tray icon: clean crisp glyph with subtle dot indicator (Green `#34D399` = active, Gray `#6B7280` = paused).

## Motion & Transitions
Keep animations crisp, cheap on GPU, and non-distracting:
- **Toast enter:** `opacity 0 -> 1`, `translateY(8px -> 0)`, `120ms ease-out`.
- **Toast exit:** `opacity 1 -> 0`, `translateY(0 -> 4px)`, `180ms ease-in`.
- **Quick-Input open/close:** `opacity` + `scale(0.98 -> 1)`, `110ms ease-out`.
- **Hover/focus controls:** `100ms ease`.
- **Loading state:** Smooth thin circular spinner (`14px`, `1.5px` stroke) using `--accent`.
- **Copy confirmation:** Inline checkmark morph in `--success` + subtle label `"Đã copy"` (or localized equivalent).
- Respect `prefers-reduced-motion: reduce`.

## Component & Window Layouts

### 1. Translation Toast Window
- Max width: `380px` (capped at `32%` of active monitor width). Transparent outer window, tight card padding `10px 14px`.
- Top row: Language direction pill (`ZH → VI`) on left + tiny subtle provider tag or warning icon if fallback/error on right.
- Main row: Plain-text translated result (clamped to 4 lines visually with clean ellipsis if very long).
- Optional thin bottom progress bar (`2px`, `--accent` at 50% opacity) shrinking over display duration to subtly show remaining time.
- Max **2 stacked toasts** with `8px` gap. Newest pushes oldest out cleanly.
- Error variant: left `2px` accent stripe in `--danger`, concise localized message, auto-dismisses cleanly.

### 2. Quick-Input Bar Window
- Centered horizontally near top-third or upper-center of active monitor (never covers bottom chat box or crosshair center), width `520px` (capped at `90%` monitor width), compact single-line height `~52px`.
- Horizontal flex layout:
  1. Left clickable/Tab-cycled pill: e.g. `VI → ZH-CN` (with crisp `--accent-soft` hover).
  2. Center borderless text input with subtle placeholder (`Gõ để dịch... · Tab đổi đích · Enter copy`).
  3. Right status slot: keycap hint (`↵`) in idle → spinner while translating → green check + short translated preview line underneath (~`900ms`) before auto-hide.
- Subtle inline footer strip only when displaying the brief post-submit preview or an error message.

### 3. Settings Window
- Compact fixed/min comfortable size: `780 × 540px` (resizable cleanly).
- **2-column layout:**
  - Left sidebar (`200px`, `--bg-app`, subtle right divider): app wordmark + tiny green/gray status pill, 4 clean nav items (`Ngôn ngữ & Phím tắt`, `Overlay`, `Dịch & API`, `Bảo mật & Giới thiệu`), bottom version label.
  - Right content area (`--bg-surface` cards on `--bg-app`, generous `24px` padding, max reading width cleanly aligned).
- Custom **Toggle Switch** (`36 × 20px`, pill track, smooth thumb slide) for all booleans — no raw checkboxes.
- **Required visual states** across every view: `idle`, `loading`, `success`, `error`, `empty` (e.g., no API key configured yet shows calm inline setup banner + direct button to configure).
- Dedicated **"Hiện thử Toast"** (Preview Toast) primary-outline button in Overlay settings so users tweak corner, opacity, and font size live without opening a game.
- **First-Run Disclaimer Modal:** Clean centered Dark Glass modal shown strictly once on first launch (`460px` max width), concise 4-bullet notice, single primary `"Đã hiểu & Bắt đầu"` button.

### 4. Custom Scrollbar & Focus Accessibility
- Thin dark custom scrollbar (`6px` width, `rgba(255,255,255,0.14)` thumb, transparent track).
- Visible keyboard focus rings (`2px solid var(--accent)` outline offset) for Settings navigation.
