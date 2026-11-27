# Pass 16 — Journal + adjacent shop trade

Locked from user prompt 2026-11-27.

## Journal (J)
- **J** opens the journal.
- Shows currently open quests with:
  - Quest description/type
  - Level (map/zone level of the quest)
  - Progress (e.g. 3/5)
- Option to **delete/abandon** a quest from the journal (not only Shift+E at giver).
- Esc closes journal. Document controls in UI + player docs.

## Backpack + shop trade (adjacent)
- When the player is **adjacent** to an NPC or shop, pressing **B** opens the backpack **and** the shop/NPC inventory (split view).
- In that state:
  - Select an item in the **backpack** and press **T** → trade it **to** the NPC/shop.
  - Select an item in the **NPC/shop inventory** and press **T** → trade it **to** the player backpack.
- When not adjacent, **B** behaves as normal backpack-only.
- Handle empty slots, full bag, and gold/prices sensibly if shops already have prices; if free trade stub, note it in build notes. Prefer using existing shop pricing if present.
- Tab or arrows to move selection between player bag and shop pane.

## Deliverables
- `C:\xampp\htdocs\QuestThroughEldermere`
- design-lock + player docs (controls)
- `docs/docs/build-notes-pass16-journal-trade.md`
- Demo `media/pass16-journal-trade-demo.png`
- Rebuild portable; branch `cursor/pass16-journal-trade-<shortid>`
