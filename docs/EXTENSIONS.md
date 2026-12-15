# Extensions and English-only UI

Lite RSCode keeps the VS Code extension host and API. Extensions are searched, installed, updated and removed through [Open VSX](https://open-vsx.org) (`port/product.json` `extensionStores`). Lite RSCode never redirects to the Microsoft marketplace and makes no compatibility guarantee beyond what the host actually implements: an extension that needs a proposed API, a Microsoft service or a bundled component Lite RSCode removed may not work.

## Shipped built-ins: a strict allowlist

Only these upstream built-in extension folders ship by default (`exthost/src/scan.rs::ALLOWED_BUILTINS`; packaging reads the same list through `port/tools/shipped-files.ts`):

- Git: `git`, `git-base`, `merge-conflict`
- Markdown: `markdown-basics`, `markdown-language-features`, `markdown-math`
- JSON/JSONC: `json`, `json-language-features`, `configuration-editing`
- JavaScript/TypeScript: `javascript`, `typescript-basics`, `typescript-language-features`, `npm`
- HTML/CSS: `html`, `html-language-features`, `css`, `css-language-features`, `emmet`
- Browser/workbench helpers: `simple-browser`, `search-result`
- Themes/icons: `theme-defaults`, `theme-seti`, `theme-modern-icons`

Everything else upstream bundles — Copilot, Microsoft/GitHub authentication, tunnels, other language servers and debuggers (including js-debug), notebooks, language packs and the rest — does not ship. Install what you need from Open VSX. No port or fetched built-in extensions ship either (`portBuiltInExtensions` and `builtInExtensions` are empty in `port/product.json`), and no `extensionEnabledApiProposals` are granted to Copilot, Microsoft, remote or other named extensions.

## English-only UI

Menus, commands, dialogs, notifications, settings and views are English only. `--locale`, `argv.json` `locale`, the OS locale and installed language packs never switch the workbench UI; Configure Display Language explains this instead of offering packs. No non-English UI language pack is bundled.

This does not remove programming-language support: syntax highlighting, language servers you install, and extension manifests keep working. An extension's own localized strings are its own business; the workbench around it stays English.
