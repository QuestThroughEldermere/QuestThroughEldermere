# Build notes — Pass 16 Journal + adjacent shop trade (QTE-22)

**When:** 2026-11-27 (Australia/Sydney)
**Tree:** `C:\xampp\htdocs\QuestThroughEldermere`
**Branch:** `cursor/pass16-journal-trade-3546`
**Design:** `docs/design-pass16-journal-trade.md`

## Journal

- **J** opens `Screen::Journal` listing open quests with type, **map/zone level**, and **progress** (`n/target`, READY when turn-inable).
- **Delete / Backspace** calls `abandon_from_journal` (same cleanup as Shift+E at giver).
- Esc / **J** close. Soft limit remains one active quest; `open_quests()` returns the active set.

## Trade

- New `src/shop.rs`: `ShopLedger` + per-cell stock, `item_buy_price` / `item_sell_price` (sell = half buy, min 1g).
- Adjacent to `&Q` or `$`: **B** opens backpack **and** shop pane (`trade_mode`).
- Not adjacent: backpack only.
- **Tab** toggles panes; Left/Right at a pane edge also switches. **T** sells (bag→shop) or buys (shop→bag). Handles empty/full/gold.
- Stock cleared on map travel / new play. In play, **T** still toggles torch.

## Demo

```
quest_through_eldermere.exe --demo-mode pass16 --demo-screenshot media\pass16-journal-trade-demo.png
```

Also: `--demo-mode journal` for the journal screen.

## Build

`cargo build --release` — OK; portable refreshed.