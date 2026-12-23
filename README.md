<p align="center">
  <img src="assets/icon.png" width="104" height="104" alt="">
</p>

<h1 align="center">MacTreeSize</h1>

<p align="center">
  A native macOS disk space analyzer. Scan a drive or folder, see which files take up the most space, and preview them before you decide what to remove.
</p>

<p align="center">
  <a href="#get-started">Get started</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#keyboard-shortcuts">Keyboard shortcuts</a>
</p>

[![MacTreeSize in dark mode with the Video folder selected in both the file tree and space map](assets/mactreesize-app.png)](assets/mactreesize-app.png)

*Split view of a sample media library. Video accounts for 21 GB of the folder’s 54.2 GB logical size.*

## Get started

MacTreeSize runs on **macOS 13 or later**. The universal ZIP on [GitHub Releases](https://github.com/ariqpradipa/MacTreeSize/releases) supports both Apple Silicon and Intel. Check the release notes for signing status. macOS may block downloads that Apple hasn't notarized.

To verify a download, put the ZIP and `SHA256SUMS` from the same release in one folder and run `shasum -a 256 -c SHA256SUMS` there. Once the check passes, extract the ZIP and move **MacTreeSize.app** to Applications.

### Build from source

Install stable Rust with Cargo and Xcode with the Metal toolchain. Check that `xcrun -sdk macosx metal --version` works before building.

```sh
git clone https://github.com/ariqpradipa/MacTreeSize.git
cd MacTreeSize
./scripts/bundle-macos.sh
open dist/MacTreeSize.app
```

You can also run directly from the repository and pass a folder to scan on launch.

```sh
cargo run --release -- "$HOME/Downloads"
```

### Your first scan

1. Choose **Scan Folder** (`⌘O`) or select **Scan Drive** to inspect a whole volume.
2. In **Split**, select a row to locate it on the space map. Double-click a folder to look inside. Right-click the map to go up one level.
3. Click a category in the storage bar to narrow the list, or press `⌘F` to search by name. Open **Filters** to combine size, age, and folder criteria.
4. Select a file and press `Space` for Quick Look or `⌘⇧R` to reveal it in Finder. **Move to Trash** asks for confirmation. **Close Scan** returns to the overview and leaves your files in place.

## Screenshots

| Drive overview · Dark | Analytics · Light |
| :---: | :---: |
| [![Drive capacity, available space, and the four Smart cleanup presets](assets/overview.png)](assets/overview.png) | [![Storage by category and the largest files in the sample media library](assets/analytics.png)](assets/analytics.png) |

Click any screenshot to open the full-resolution image, or [view the full treemap](assets/workspace.png). The drive capacity, storage usage, and files in these screenshots are all examples.

## Explore a scan

| View | Shortcut | What you can do |
| --- | --- | --- |
| Split | `⌘1` | Compare exact sizes with the space map. The panes stack in narrow windows. |
| List | `⌘2` | Expand folders in place and sort by name, size, item count, or modification date. |
| Treemap | `⌘3` | Give the map the full workspace. Larger tiles represent larger items. |
| Analytics | `⌘4` | Compare categories and inspect up to 50 of the largest files and apps. Hover over a bar to see its filename and size. |

### Smart cleanup

With a scan open, presets filter the current folder. From the overview, they scan your home folder, except **Caches & Temp**, which starts in `~/Library/Caches` when available.

| Preset | Matches |
| --- | --- |
| Large Files | Files and folders of at least 100 MB |
| Old Files | Items last modified at least 180 days ago |
| Caches & Temp | Names such as `Caches`, `tmp`, and `Logs` |
| Developer Files | Names such as `node_modules`, `target`, `DerivedData`, and `.git` |

Presets only find matches. Review them individually, especially `.git` directories, which can contain unpublished work.

### Understanding the numbers

**Disk size** measures allocated storage. **Logical size** measures the length of a file in bytes. A sparse file can have a large logical size while occupying very little disk space. Press `⌘⇧D` to switch between the two.

MacTreeSize counts hard-linked file data once per scan and does not follow symbolic links. If macOS denies access to a folder, its contents are missing from the total. Check **Analytics** for the number of skipped entries.

**Export CSV** (`⌘E`) includes both sizes and full paths for the focused folder and its descendants, even when the onscreen list is filtered.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `⌘O` / `⌘R` | Choose a folder / rescan the original location |
| `⌘.` | Stop a scan |
| `Esc` | Dismiss a confirmation, leave search, stop a scan, or clear filters |
| `⌘F` or `/` | Focus search |
| `↑` / `↓` | Select the previous / next item |
| `→` / `←` | Expand / collapse a folder |
| `Return` or `⌘↓` | Enter a folder or open a file |
| `Delete` or `⌘↑` | Go to the parent folder |
| `⌘[` / `⌘]` | Go back / forward |
| `Space` or `⌘Y` | Preview with Quick Look |
| `⌘⇧R` | Reveal in Finder |
| `⌘C` | Copy the full path |
| `⌘⌫` | Request Move to Trash |
| `⌘E` | Export CSV |
| `⌘1` through `⌘4` | Switch between Split, List, Treemap, and Analytics |
| `⌘\` | Toggle the sidebar |
| `⌘⇧D` | Switch between disk and logical size |
| `⌘⇧.` | Show or hide hidden files |
| `⌘⇧T` | Switch between dark and light themes |

## Development

MacTreeSize uses Rust, [GPUI](https://gpui.rs/) for the native interface, and Rayon for parallel directory scans. See the [project structure](docs/PROJECT_STRUCTURE.md) for the scanner, file model, and rendering code.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
```

GitHub Actions runs these checks on pull requests. Pushes to `main` and manual runs also build a universal ZIP. See the [release guide](docs/RELEASING.md) for local packaging, Apple signing, and publishing with a version tag.

## License

Copyright © 2026 Ariq Pradipa Santoso.

MacTreeSize is licensed under the [GNU General Public License, version 3 only](LICENSE) (`GPL-3.0-only`).
