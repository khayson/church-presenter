# Operator desk design brief

## What EasyWorship 7 gets right (keep)
- Four zones: Schedule (left), Preview and Live (side by side), Library with tabs along the bottom (Songs, Scriptures, Media, Presentations, Themes).
- Preview shows every slide of the item as a readable block with its label (Chorus 1, Verse 1), not a cramped list. The operator reads ahead.
- A small output thumbnail with "Slide 1 of 5" and prev/next under each panel.
- Library: category list on the left, a table or thumbnail grid on the right, a count at the bottom.
- Schedule rows: thumbnail, title, notes. Alerts (nursery number, message ticker). Logo, Black and Clear buttons.

## Where EasyWorship hurts (fix)
- On a laptop the Live panel collapses to a sliver about 80 px wide; you can't read what is live.
- Pressing Enter in the library sends straight to Live. One wrong key and the congregation sees it.
- A multi-verse reference is crammed onto one slide in small text.
- Glossy icons, blue gradient bars and colour-coded headers everywhere: everything shouts, so nothing stands out.
- Pop-up dialogs at start-up and on close.

## Our rules
- **One bold thing:** broadcast tally lights. Preview has a green tally edge, Live has a red one, but only while something is on screen. Everything else stays quiet.
- **Colour (named):** ground `#1A1C21`, surface `#22252B`, raised `#2B2F36`, line `#363B44`, text `#E8EAED`, muted `#9AA1AC`, tally red `#E5484D`, tally green `#46A758`, focus blue `#5B8DEF`. Colour is never the only signal: tallies come with words ("Live", "Preview").
- **Type:** Segoe UI Variable for the desk (native to Windows 11, real weights); Noto Sans only on the projector screens (ɛ, ɔ). Scale 12 / 14 / 16 / 20. Sentence case everywhere: no all-caps labels, no middle-dot strings, no arrow-suffixed buttons.
- **Icons:** one outline set (Lucide paths, 2 px stroke), always paired with a label or an accessible name. No emoji.
- **Spacing:** 4 / 8 / 12 / 16 / 24 px.
- **Motion:** none on load. A 120 ms tally fade when Live changes is the only animation; it is turned off when the system asks for reduced motion.
- **Safety:** nothing reaches Live without Go Live, a double-click or Ctrl+Enter. Esc clears.
- **Content-agnostic:** every item is a list of slides; the library has one tab per content type.
