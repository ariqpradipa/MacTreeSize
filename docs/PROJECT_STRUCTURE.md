# Project Structure: MacTreeSize (Rust + GPUI)

MacTreeSize 2.0 is a complete Rust rewrite built directly on **[GPUI 0.3](https://gpui.rs/)** (`gpui` + `gpui_platform`).

## Directory Overview

```text
MacTreeSize/
├── .github/workflows/ci.yml    # Pull request checks, universal builds, and GitHub Releases
├── Cargo.toml                  # Rust crate manifest & release LTO profile
├── assets/
│   ├── drive*.png              # Layered drive artwork for dark and light themes
│   ├── mark.png                # Small titlebar icon
│   └── icon.png                # App icon source used for macOS .icns bundling
├── scripts/
│   ├── bundle-macos.sh         # Builds a native or universal MacTreeSize.app
│   ├── notarize-macos.sh       # Optional Developer ID signing and notarization
│   └── package-release.sh      # Creates and verifies the release ZIP and checksum
├── docs/
│   ├── PROJECT_STRUCTURE.md    # Architecture reference
│   └── RELEASING.md           # Release workflow and signing setup
└── src/
    ├── main.rs                 # App entrypoint, native menus, keybindings, transparent titlebar window
    ├── assets.rs               # Embedded PNG artwork and SVG icons implementing gpui::AssetSource
    ├── theme.rs                # Dark and light theme design tokens + semantic category colors
    ├── format.rs               # SI byte formatting, counts, durations, relative timestamps
    ├── treemap.rs              # Bruls–Huizing–van Wijk squarified treemap layout & hit-testing
    ├── scanner/
    │   └── mod.rs              # Parallel Rayon work-stealing scanner, APFS & hardlink dedup, lock-free progress
    ├── model/
    │   ├── mod.rs
    │   ├── tree.rs             # Contiguous arena FileTree + NodeId, tree flattening, soft-delete, CSV export
    │   ├── category.rs         # FileCategory classification & zero-overhead extension lookup
    │   ├── filter.rs           # FilterState, SmartFilter, ScanPreset, SizeMode, SortColumn
    │   ├── volume.rs           # Native macOS mounted volume enumeration via POSIX getfsstat/statfs
    │   └── persistence.rs      # JSON persistence for Favorites, Recent Scans, theme & size preferences
    └── ui/
        ├── mod.rs              # GPUI action definitions
        ├── app_view.rs         # Root MacTreeSizeView entity, scan polling loop, keyboard/action routing
        ├── header.rs           # Unified transparent macOS titlebar, history nav, clickable breadcrumbs, search
        ├── sidebar.rs          # Collapsible 4-section sidebar (Volumes, Locations, Smart Cleanup, Recent)
        ├── filter_bar.rs       # Interactive macOS Storage-style Category Bar, Smart Filter pills, View switcher
        ├── file_table.rs       # Virtualized uniform_list hierarchical tree table with share bars & sorting
        ├── treemap_view.rs     # Metal GPU canvas treemap with clipped labels & bidirectional hover/click sync
        ├── analytics_view.rs   # Category breakdown and interactive file ranking
        ├── welcome_view.rs     # Drive overview, cleanup presets and live scan progress
        └── status_bar.rs       # Selection inspector, 1-click native actions, Trash confirmation & toast banner
```

## Key Architectural Decisions

1. **Flat Arena Tree (`FileTree`)**: Every scanned entry lives in a single contiguous `Vec<FileNode>` indexed by `NodeId(usize)`. This eliminates reference cycles, reduces memory overhead, accelerates tree walks/filters, and enables instant O(depth) size propagation when trashing items.
2. **Lock-Free Parallel Scanning**: Rayon worker threads build per-directory `RawNode` subtrees without acquiring a shared tree lock, flattening into the arena in a single fast pass after traversal. Only files with `st_nlink > 1` check a 64-shard `HardlinkTracker`.
3. **Zero-Jank Reactive UI**: Scanning runs on a dedicated OS thread pool and updates lock-free atomic counters (`ScanProgress`), polled every 40 ms on the GPUI executor. Derived views (`visible_rows`, `category_stats`, `largest_files`) are cached and recomputed only on state mutations.
4. **Pure GPU Rendering**: Interface glyphs are embedded monochrome SVGs rasterized cleanly by GPUI's `resvg` alpha-mask renderer; the file list uses `uniform_list` virtualization; and the squarified treemap paints directly to Metal quads and shaped text lines via GPUI `canvas`.
