# For everyone, in every language

Cheap when planned from the start, expensive afterwards. Do both before art is final.

## Access

| For | Do |
|---|---|
| Low vision | text at least 18 px at 1080p on a desk, 28 px on a television, 12 pt on a phone (16 pt for reading); scalable to 200%; outline or plate behind text on pictures |
| Colour blindness | shape or symbol as well as colour; check with a filter |
| Deaf, or sound off | subtitles with speaker, on by default; direction of important sounds shown |
| Limited movement | remap all, hold becomes toggle, no fast tapping required, aim help, slower speed |
| Motion sickness | switch off shake, bob and blur; field of view slider in 3D |
| Photosensitivity | never more than 3 flashes a second over large areas |
| Reading, attention | short text, goal always available, pause at any time, even in cutscenes |
| Blind players | menus with names for screen readers (Godot's accessibility properties on `Control`) |

On first start follow the system's settings (text size, reduced motion, screen reader) and show one small button to this screen; do not make it a gate before play. Options are never punished: no lost achievements.

## Language

- No text in code or pictures. `tr("KEY")` with a CSV or PO file. Keys by meaning (`SHOP_BUY`), not by wording.
- Whole sentences with placeholders: `{name} found {count} shells`. Plurals through `tr_n`.
- German is about 30% longer than English, and Chinese shorter. Containers grow; nothing has fixed width.
- Fonts must hold **all** letters, stacked accents included (Vietnamese `ế`, `ặ`). Missing letters appear as boxes: test the whole table, set fallback fonts. Line height for accents.
- Arabic and Hebrew mirror the layout. Leave this on by using containers.
- Numbers, dates and currency by locale. Sort by language rules.
- Test with **fake translation** first: `[!!! Šéttîñgš !!!]`. It exposes fixed text, cut-off boxes and missing letters without any translator. Godot has pseudolocalization in the project settings.
- Translators get the note, the speaker, the limit and a picture. A native speaker plays the result. Machine translation is a draft.
- Culture: gestures, colours, religion, maps and flags. Ask someone from there.

## Check by machine

Each key in each language, same placeholders, length limit, all characters in the font, and one screenshot per screen and language on a sheet.

## Done when

The game can be finished without sound, without colour and with one hand, and the longest language shows no cut-off text.
