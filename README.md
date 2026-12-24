# MyPublisher — Pure-Rust WebAssembly Desktop Publishing PWA

**MyPublisher** is a 100% pure-Rust, offline-first **Progressive Web App (PWA)** clone of **Microsoft Publisher** (replicating the Office 2019–2021 / Microsoft 365 Fluent Ribbon, Backstage, and controls).

- **Live PWA (GitHub Pages)**: https://alanreeves.github.io/MyPublisher/
- **Automated Deployment**: Pushes to `main` automatically run unit tests, compile the WebAssembly PWA with Trunk, and deploy to GitHub Pages via `.github/workflows/deploy-pages.yml`.

## Highlights
- **Office 2019–2021 / M365 Publisher UI**: Signature `#077568` teal chrome, Quick Access Toolbar, `"Tell me what you want to do"` (`Alt+Q`) command search, full Backstage (`File`) view, 7 permanent Ribbon tabs (`Home`, `Insert`, `Page Design`, `Mailings`, `Review`, `View`, `Help / Learn`), and 5 dynamic color-coded Contextual Tabs (`Text Box Tools`, `Drawing Tools`, `Picture Tools`, `Table Tools`, `Master Page`).
- **Desktop Publishing Engine (Pure Rust)**:
  - Exact integer **EMU** coordinate system (`914,400 EMU = 1 inch`) supporting Inches, cm, mm, Points, and Picas.
  - Multi-frame **Linked Text Stories** with overflow `...` detection, `Create Link` / `Break Link`, AutoFit (`Best Fit`, `Shrink on Overflow`, `Grow to Fit`), Columns, **Drop Caps**, Bullets/Numbering, Tab Stops with leaders, Baseline Grid snapping, Hyphenation, and real-time **Text Wrapping** (`Square`, `Tight`, `Through`, `Top & Bottom`, `None`).
  - **60+ Parametric AutoShapes** with adjustment handles, **WordArt**, **Pictures** (Crop, Crop to Shape, Brightness/Contrast, Recolor, Captions, Graphics Manager), **Tables** (Merge/Split, Diagonals, Row/Col editing), and **Building Blocks** (Page Parts, Dynamic Gregorian Calendar Generator, Borders & Accents, Advertisements).
  - **Master Pages**, **25 Color Schemes**, **16 Font Schemes**, **13 Blank Page Sizes**, **14 Built-In Styled Templates**, and **Business Information Sets**.
  - **Mail Merge & Catalog Merge**: Built-in editable Recipient List + CSV / TSV / JSON import, `«Merge Fields»`, Live Preview stepper, Mail Merge, and Catalog Merge repeating grids.
  - **Print-Ready PDF & Commercial Prepress**: Pure-Rust PDF 1.7 exporter (`pdf-writer`) with **RGB / DeviceCMYK**, `/TrimBox` & `/BleedBox`, **Crop Marks**, **Registration Marks**, **CMYK Color Bars**, **Page Info**, **Imposition** (Side/Top-Fold Booklets, Quarter-Fold Greeting Cards, Tent Cards, Multi-up Business Cards, Tiled Posters), **PNG / JPEG / SVG** export, and **Pack and Go** commercial ZIP bundles.
  - **Design Checker & Offline Spell Checker** with one-click Quick Fixes.
- **Full Interactive Tutorial & Searchable Reference Manual**:
  - **12 Guided Hands-On Modules** with starter sample publications, pulsing **Spotlight** button highlights, and automatic step verification.
  - **Searchable In-App Reference Manual** with one-click printable HTML manual export.

## Running Locally

### Prerequisites
- Rust toolchain with `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`)
- `trunk` (`cargo install trunk`)

### Development Server
```powershell
trunk serve --open
```
Then open `http://127.0.0.1:8765` (and click the browser's **Install App** button to install MyPublisher as a standalone offline desktop PWA).

### Production Release Build
```powershell
trunk build --release
```
The self-contained static PWA is emitted into `dist/` and can be hosted on any static host or served locally.

### Running Pure-Rust Engine Tests
```powershell
cargo test --workspace --exclude mypub-app
```
