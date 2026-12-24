# MyPublisher — Product Architecture & Development Plan

MyPublisher is a pure-Rust, 100% client-side, offline-first Progressive Web App (PWA) clone of Microsoft Publisher (Office 2019–2021 / Microsoft 365 Fluent UI).

## Workspace Crates
- `crates/mypub-model`: Core DTP DOM, integer EMU coordinates, RGB/CMYK/Spot/Scheme colors, styles, schemes, Master Pages, Stories, Mail Merge schemas, and transactional Command/Undo stack.
- `crates/mypub-text`: Pure-Rust typography layout engine, multi-frame linked story flow, overflow detection, AutoFit, columns, drop caps, tabs, lists, hyphenation, and text wrap contours.
- `crates/mypub-layout`: Geometry, spatial hit-testing, marquee & multi-select transforms, magnetic snapping, Smart Alignment Guides, grouping, alignment/distribution, Z-order, and Scratch Area.
- `crates/mypub-render`: Pure-Rust Canvas 2D, SVG, and pixel raster rendering backends for Single/Two-Page Spreads, Master Pages, guides, bleed, and selection handles.
- `crates/mypub-io`: Native `.mypub` ZIP format, print-ready PDF (`pdf-writer`) with DeviceCMYK/Spot colors, bleed/crop/registration marks, booklet & folded imposition, PNG/JPEG/SVG export, Pack and Go bundles, and CSV/TSV/JSON Mail Merge loaders.
- `crates/mypub-check`: Design Checker preflight rules and offline Spell Checker.
- `crates/mypub-templates`: Blank page sizes, 15+ styled templates, Color Schemes, Font Schemes, Building Blocks (Page Parts, Dynamic Calendars, Borders & Accents, Advertisements), and Business Information sets.
- `crates/mypub-tutorial`: 12-module interactive guided tutorial engine with live command verification, starter sample publications, and a full searchable Reference Manual.
- `crates/mypub-app`: Leptos (CSR) WASM PWA frontend replicating the Office 2019–2021 / M365 Ribbon, Backstage, Contextual Tabs, Page Navigation, Rulers, Scratch Area, Task Panes, Status Bar, File System Access API, and IndexedDB autosave.
