# Build Notes — Pass 7 (Detailed ASCII portraits) — redo

## Goal
Portraits must **fill** the ~200×200 yellow frame with dense, readable ASCII — not a tiny 12-line icon.

## Implementation
- `src/portraits.rs`: **36×28** glyph grids per variant (race × sex × 4 bases / 8 cycle faces)
- Density ramp `.:;-=+*#%@` for dithered face planes, hair, features
- Distinct traits: Elf pointed ears, Ork tusks, Lizardfolk snout/scales, Dwarf beard/stockiness, Human hair variety
- Renderer tiles each glyph into a **cell rect** covering the full panel (fill + ink character) so the frame is packed
- Labels: **name above**, **species below** (`Race · Sex`)

## Demo
```
quest_through_eldermere.exe --demo-screenshot media\pass7-portraits.png --demo-mode portraits
```
Measured panel fill ~70%+ non-black samples after cell tiling (was ~20% with spaced text-only draw).

## Build
`cargo build --release` — OK