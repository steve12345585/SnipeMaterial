# SnipeMaterial app icon

Every slot renders from the SnipeMaterial master (`SNIPEMATERIAL-icon.png`,
`logo-assets-export/Craft`); the SVGs are vector traces of the raster master. The upstream
engraved-rhino icon no longer ships.

Regenerate derivatives after changing the master with `packaging/icons.sh`.

## Files

| File | What | Used by |
|---|---|---|
| `snipematerial.svg` | master (vector trace) | source for everything below |
| `snipematerial-small.svg` | lighter variant (vector trace) | `hicolor/scalable` |
| `snipematerial-1024.png` | full tile, 1024 px | docs, store listings |
| `hicolor/<size>/apps/com.snipebrowser.snipematerial.png` | 16-512 px PNGs | Linux packages; the 256 px one is the runtime window icon and the README icon |
| `snipematerial.ico` | Windows icon (16-256 px) | embedded in the `.exe` |
| `snipematerial.icns` | macOS icon (16-1024 px) | the `.app` bundle |
