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

## The arrangement
The panels follow the flow of Pewbeam's operator screen, which the church asked for: library tabs and projector controls along the top; live display above, library and preview below; output and schedule on the right. The code, colours, icons and names are our own, and stay that way: don't copy their branding, artwork or Bible text.
When speech detection arrives, the transcript and the verses it heard go to the left of the live display.

## Our rules
- **One bold thing:** the output panel is the tally light. It is solid red, and says "On screen", whenever the congregation can see something, and grey when they can't. Everything else stays quiet.
- **Red and green mean one thing each:** red is Live, green is Preview (the slide, the schedule number, the chosen row). Go live is red because it causes red. No other colours on the desk, and colour never stands alone: the words are always there too.
- **Slides look like slides:** every slide is a true miniature drawn by the projector's own renderer (Screen.svelte), never a text summary. What the operator sees is what the hall gets.
- **Greys:** neutral, no blue tint, like a video grading desk, so pictures are judged in their true colours. The values are at the top of ui/src/app.css.
- **Panels, not cards:** flat regions that meet at dark seams, and the seams are what you drag to resize. No floating rounded boxes, shadows, gradients or coloured edge stripes.
- **Type:** Source Sans 3 on the desk, 17 px, bold for titles. The projector uses the theme's font. Every font must have ɛ ɔ Ɛ Ɔ. Sentence case everywhere: no all-caps labels, no middle-dot strings, no arrows on buttons.
- **Words:** say what it does ("Show alert", "Projector is off"). An empty area shows something to use where it can (Scripture lists the books of the Bible); otherwise it says what to do next.
- **Icons:** one outline set (Lucide paths), with a label or an accessible name. No emoji.
- **Targets:** buttons are 40 px tall (32 px for the schedule file buttons).
- **Motion:** none, except the 120 ms change of the output panel; it is off when the system asks for reduced motion.
- **Safety:** nothing reaches Live without Go live, a schedule row's play button, a double-click or Ctrl+Enter. Esc clears. Editing a theme never changes what is already live.
- **Content-agnostic:** every item is a list of slides; the library has one tab per kind of content.
