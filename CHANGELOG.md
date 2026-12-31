# Changelog

## [1.0.4] - 2026-12-31

Improved readability and overflow handling in the selection translation popup.

- Replaced the clipped single-line primary translation with a multiline field that wraps and scrolls.
- Kept additional meanings in their own multiline scrollable field and made the popup resizable.
- Applied configured font sizes as explicit pixel heights so the word and primary translation have a visible size hierarchy.

See [the release notes](docs/releases/v1.0.4.md) for details.

## [1.0.3] - 2026-12-31

Refined the About page and selection translation card.

- Moved creator and website details to a centered footer in About.
- Added a larger primary translation, a smaller field for additional meanings, and separate fields for the selected word, pronunciation, synonyms, and example.
- Added separate font-size controls for each translation section and settings to hide pronunciation or examples.
- Applied the Windows Explorer visual theme to the Settings dropdowns.
- Added a small translation icon beside selected text and positioned the translation popup by the selected text when the foreground app exposes selection bounds through UI Automation.

See [the release notes](docs/releases/v1.0.3.md) for details and limitations.

## [1.0.2] - 2026-12-31

Polished the translation popup and main window behavior.

- Fixed the popup settings shortcut so opening Settings no longer closes the Settings window with its owner popup.
- Made long dictionary details scrollable and changed the copy control to an icon with a hover tooltip.
- Added a minimum main-window size, a bottom-left startup position, and clearer hover feedback on buttons.

See [the release notes](docs/releases/v1.0.2.md) for installation details and known limitations.

## [1.0.1] - 2026-12-31

Refreshed the Windows desktop experience.

- Added a resizable main search window that opens from the executable and tray icon.
- Added a compact dismiss-on-outside-click popup for selected text, with translation, pronunciation, synonyms, settings, and copy controls.
- Switched the floating badge to the supplied LingoLumia logo and removed its full-exit action.
- Kept full application exit in the tray's right-click menu.
- Removed always-on-top behavior from the main, settings, and translation windows.

See [the release notes](docs/releases/v1.0.1.md) for installation details and known limitations.
