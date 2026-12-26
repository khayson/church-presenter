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
Three screens, named for when they are used: **Prepare**, **Service**, **Bible**. Before, seven sections and thirty buttons were on one screen, with the same verse in four of them. The church asked for everything needed in a service to stay in view, but calm, and for something that is not like other church software. So sections were joined, not hidden, and each screen answers one question.

**Service** (rules in service.ts):
- **The brush stroke is the service.** The order of service runs along the stroke of the logo (ServiceLine.svelte): white behind, red where it is, grey ahead.
- **Red is what the church sees, amber is what comes next.** Whatever is clicked, anywhere, becomes Next; Space, Show next or a double-click shows it. So a wrong click never reaches the projector. When nothing was chosen, Next is the slide after this one, then the next item of the service; after a verse that is not in the service, the next verse of the Bible; after a video or song put in between, the item it interrupted goes on.
- **Listening** on the left: the words as they are spoken, and every verse on the spot where it was named. "Wait in Next": a verse that is clearly named waits in Next and its chapter opens, but only while the Bible is open and never over something the operator chose. "Show at once": it goes up by itself.
- **Live and Next** in the middle on black, with the slides of the item under them. With the Bible open they become a list of the points, which needs less room.
- **Bible or Find anything** on the right. The Bible opens by itself for a sermon or a passage, ; Ctrl+B goes to the Bible screen: the whole chapter in large text, the next verse one click away, Used today at the bottom. Find anything (Find.svelte) searches the Bible, songs, texts, slides and media together; the plus adds to the service.
- Logo, message, screens and themes are under More.

**Bible** is for speed: books and chapters always on the left, the chapter in large text, what is on the screen and next on the right. What can be done with a chosen verse stands right under it: Show it now, Open the chapter, Add to the part that is on. Show it now is also Enter, Space, or a second click; Enter used to do nothing on a chosen verse, and the church thought selecting was broken. The search forgives (look_up in lib.rs, from certain to likely): a reference, a reference typed in a hurry or misspelt, the words as they stand, the verses with most of the words, spelt nearly the same. Passages known by a name ("fruit of the spirit", "love is patient") are in topics.csv. When it guesses it says so; notes and listening never guess. Opening a chapter never changes Next. It is the same page as Service, arranged by CSS (`.book`), so the verse, the chapter and Listening carry on when the operator goes back and forth.

**A service is a sequence of parts** ("Opening prayer", "Sermon"), as the church itself thinks of it, and each part holds any number of things to show, or none (`Part` in service.ts). A part with nothing in it keeps its place: when it is reached the church sees a black screen, and something can be put in at that moment with Add beside its name. The stroke in Service shows the parts; a hollow dot is still empty.

**Prepare** starts with ready orders of service (ORDERS), so nobody faces an empty page. On the left are the parts with their things under them, moved by dragging or Alt and the arrows. On the right is the part that is open: what is in it, ready-made slides that go with its name (readyFor), one click each, and the kinds of things to add. It has no Go live and no output, and no key shows anything from it. Editors take the whole screen, and Done goes back to where they were opened from, also in the middle of a service (enter and leave in Operator.svelte).

Words on the desk are plain: On the screen, Next, Show next, Change. No button is only an icon, except arrows and crosses. How it works is written in the empty screen until somebody has read it.

In Auto a verse goes live once it is sure (heard the same way twice, or in a finished phrase), a chapter alone waits for its verse, a quotation never replaces a song or a picture, and nothing interrupts a video.

Songs and texts are written in one editor (Editor.svelte), which takes the schedule's place and widens the right side. It never covers the desk: while a song is being written the operator can still find a verse (Ctrl+B goes to the Bible search from anywhere), use the verses heard, and press Next slide, Black and Clear. No other key pressed in the editor reaches the projector, Esc included. It saves as you type, so there is no Save button and nothing to answer before leaving; "Undo all" puts back what was there when it was opened. The slides are drawn beside the words. Preview and the schedule follow what is written; what is live never does. A song or text can have its own theme.

Preparing before the service starts from what the operator is given, not from an empty slide (notes.ts). New announcements and New sermon are already titled for the coming Sunday. A pasted message or an opened Word or PowerPoint file is cleaned of WhatsApp's marks and cut into slides, one per point, and each Bible reference gets its verse in the Bible chosen under Scripture. The plain words go in first, so one Ctrl+Z brings them back. A last line that starts with a long dash is the small line under the slide. Nothing is reworded: only marks are taken off and slides cut.

Sermons, the last library tab, is for after the service: every transcript by date, in one-minute paragraphs with the time and the verses under each. A sermon nobody named is called by its date.

Slides can be laid out by hand (Designer.svelte): text, rectangles, circles, lines, pictures and verses, dragged into place. The slide editor takes the place of the library and the live display, because a slide needs room; the output, Next slide, Black, Clear and the schedule stay where they are, and no key pressed in it reaches the projector. The Slides tab shows the church's own slides first and the ready-made ones under them, to preview or project at once; the pencil makes an own copy. The editor starts from ready-made slides for what a church shows in a year (templates.ts), not from an empty page. Most of them are a real photo with strong words: the photo is covered a little, or a colour runs out from the side where the words are (a rectangle that fades), so white words can be read without a box or a shadow. Words keep clear of what the photo is about as far as they can. The photos (ui/public/photos) are CC0, because the app is given away with them; no face can be recognised, and each has its credit in CREDITS.txt. Lists show the small copies. The Themes window shows them all under the example, and ten themes over a photo come with the app. Graphics that come with the app (graphics.ts) are flat drawings in up to four colours, all changeable, without gradients or shadows; they are extras, not the main look. Kente and adinkra are used where they mean something (welcome, thanksgiving, music, a child), not on everything. Loose patterns such as stars and confetti leave the middle free for words. The frame around the chosen part is white with a dark edge, so it shows on every colour. A text or song can be opened in it with Lay out by hand; the text itself stays as it is.

A slide design can also be put on words that stay ordinary words: Design in Preview, Slide design in the editor, Add from a slide design in Themes. It becomes a theme (lookOf in design.ts) with the design's shapes and pictures and the column its largest text had; the design's own words are left out, and more of a photo is covered because there are more words. One design can be for all slides or for one: then the slide's words start with a line such as [design: Harvest], which is never shown and finds the theme by its name. The chooser shows all slides along the top with the design each has; click one, or All slides, then a design. Every design is shown with the words that are being dressed. Each slide in the editor has its own Design button, and the slide editor has the same chooser for slides that are there already (it lays the words out anew; Undo brings back what was put on by hand).

**The Bible's words are never edited, not even for one service.** What can be changed freely is how they look. Text style in Preview, or Edit the slide freely in Themes, opens the slide in the slide editor with the words locked: the verse, the second language, the reference and the Bible's or song's name are parts with a `role`, which can be moved, resized, turned, coloured and hidden, with shapes, pictures and own texts beside them. It becomes a theme with a `layout` (fill in design.ts puts the words of every slide in those places; long ones get smaller to stay in their box), for this slide, all of this item, or every verse, song or text. Nothing is changed until one of those is pressed.

The words of a song, text or own slides are changed with Edit in Preview, in their own editor. A transcript is edited a paragraph at a time, and the selected part, or all of it, can be made into slides.

Themes open over the whole window, with the slide large in the middle. While they are open, no key reaches the projector.
A verse can be shown in two languages, one under the other, both at the same size and the second a little dimmer. The operator picks the second Bible once, beside the first; search, the verses heard, Next slide and the schedule all follow. A verse the second Bible doesn't have stays alone.
Asking for one verse lists its whole chapter with that verse picked, so the next verse the preacher reads is one click away.

## Our rules: Celer
The brand is Celer: black stage, white type, one brush stroke. The style guide is the church's own; the logo is in Wordmark.svelte and src-tauri/icons/icon.svg.
- **Two colours, one meaning each.** Red is only what is on the projector now: its row, its miniature, its number in the schedule, the frame of the output and the lamp. Amber is only what goes next: the row after the live one and the Next miniature. Neither is ever decoration, and the words LIVE and NEXT are there too. Everything else is white, grey or black; what is picked, pressed or the main button is white.
- **Slides look like slides:** Preview and Output are true miniatures drawn by the projector's own renderer (Screen.svelte). 
- **Near-black and flat,** so in a dark church the slides glow. Panels are divided by one-pixel lines, which are what you drag to resize. No shadows or gradients. The values are at the top of ui/src/app.css.
- **One brush stroke per screen at most** (wordmark, opening, under a reference or a song). A drawn line with round ends, never a font.
- **Type:** Inter on the desk, 14 px (the church found 13 too small). Section names are labels: Archivo 800, capitals, spaced. Titles of what is shown and the words on the projector are Archivo Black. Buttons and sentences are in sentence case. Every font must have ɛ ɔ Ɛ Ɔ: Archivo has not, so those four are made from its own shapes (scripts/build_twi_letters.py, fonts.css).
- **On the projector:** the Celer theme (`brush`) has a verse on the left with its reference over it and the Bible's name under it, and a song in the middle with its title at the bottom. A new slide fades in over the old one in 350 ms; nothing slides or zooms. Black is at once.
- **Words:** say what it does ("Show alert", "Projector is off"). An empty area shows something to use where it can (Scripture lists the books of the Bible); otherwise it says what to do next.
- **Icons:** Hugeicons, stroke rounded, the free set (hugeicons.com/icons), everywhere in the app and nothing else: the church's choice. They are in ui/src/icons.ts by the name Icon.svelte takes; copy a new one from there. With a label or an accessible name. No emoji.
- **Targets:** buttons are 36 px tall, 44 px along the top bar (32 px for the schedule file buttons, 30 px for the list/slides switch).
- **Motion:** the wordmark is drawn when the app opens, over a desk that already works; the lamp changes in 120 ms; the projector fades. None of it when the system asks for reduced motion.
- **Keys:** Space, right and down send Next, left and up back, B black, C clear, L logo, / search. Not while something is typed, and none of them reaches the projector from an editor or an open box. Esc first leaves the search, then clears.
- **Safety:** nothing reaches Live without Show next (Space, Ctrl+Enter, or a second Enter after typing a verse) or a double-click in Service or Bible. Editing a theme never changes what is already live.
- **Content-agnostic:** every item is a list of slides; the library has one tab per kind of content.
