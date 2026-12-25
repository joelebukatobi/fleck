# Fleck — how it should behave

Plain notes on the experience we want. Not a spec.

## Opening Fleck

- When you open Fleck, the **notes list** opens: every note you have, and a way
  to make a new one.
- If you had notes open when you last quit, a **dialog** appears over the list,
  dimming it, asking whether to reopen them.
  - **Reopen** — takes the theme accent colour. Those notes open, and the list closes.
  - **No thanks** — theme default. The dialog goes away and you stay in the list.
- If nothing was open when you last quit, you just get the list. No bar.
- "Open when you last quit" includes the last note you closed: closing the last
  window records what was open, the same as quitting.
- Notes deleted since then are left out.

## The notes list

Modelled on the Windows Sticky Notes list window.

- **Header:** a dropdown on the left switching between **Notes** and **Reminders**,
  then a **+** that adds one of whichever is showing, **Fleck** in the middle, and the
  window's own buttons on the right.
- **Search bar** under the header. Filters as you type, matching note names and text.
  The placeholder starts right at the bar's padding, in line with the card titles.
  The magnifier sits at the right edge; there is no clear button.
- **Notes as cards**, most recently edited first, scrolling when there are more
  than fit. Each card shows the note's name in bold, the first five lines of its
  text, and when it was last edited.
- **Every card is the same height**, whether its note is one line or a thousand.
  The name takes one line and the text five; anything longer ends in an ellipsis.
- **Plain cards for now** — theme defaults. Card colours come with the design pass.
- Renaming a note is an action on its card.
- Deleting a note is an action on its card: a trash icon in its heading strip.
- Renaming happens from the note's own menu, not the list.
  It asks first — "Delete note?" with **Delete** (destructive style) and
  **Cancel**. If the note is open in a window, that window closes.
- The darker panel the cards sit on has an **even gap on all four sides** between
  it and the window edge — including the bottom, which currently runs flush.

## Notes

- Fleck is sticky notes, not a notes app. Each note is its own window; the list
  never turns into a note.

- A note opens in its own window, and **the list stays where it is** - opening a
  note, or making a new one, never closes the list you were reading.
- Closing a note does not delete it. It goes back to the list.
- Deleting a note is its own separate action.
- An empty note — no name, no text — is thrown away when you close it.
- A new note opens at **512 × 768** — half the width of a normal COSMIC window,
  same height. Where it appears on screen is up to COSMIC.
- If you resize a note, it reopens at that size next time.

## Note colours

- **Default**: the COSMIC theme's own look — its background, text and line
  colours, following light and dark mode.
- **New notes are yellow**, the colour a sticky note is. Default follows the
  theme, which on a dark one makes a new note look like anything but a sticky note.
- Classic sticky-note yellow, plus colours people know from Linux: Pop cyan, Ubuntu orange, Debian red, Fedora blue, openSUSE green,
  Arch blue, Manjaro teal-green and Mint green.
- Any other colour fills a note's paper and its card in the notes list, exactly as it is,
  in light and dark mode alike — no tints or shades.
- The dotted lines are a darker shade of the note's colour.
- In the notes list, a coloured card's heading strip is a deeper shade of its colour
  that keeps the colour's saturation (yellow deepens to gold, not olive). The
  card's preview and time (right-aligned, below a faint line in the text colour with
  8 px above and below it) use the note's text colour; the strip's title and icons
  pick dark or white against the darker strip.
- The title bar always keeps the COSMIC theme's colours — its background, the note's
  name, Settings and the window buttons — whatever the note's colour.
- With COSMIC's frosted glass turned on, the title bar is translucent and blurred
  like other COSMIC apps; the note's paper always stays solid.
- The note's text is dark or white, whichever reads better on its colour (at least
  4.5:1 contrast), whatever COSMIC's light or dark mode.
- The colour dialog shows the swatches three to a row.

## Window title bar

- Fleck draws each note window's title bar itself, in the same style as the notes
  list's: a **settings icon** on the left (Iconoir's gear, 16 px; on hover a background and the accent colour; its menu opens flush with the button's left edge), the note's name, then
  the window buttons COSMIC is set to show.
- Drag the bar to move the window; double-click it to maximise.

## Inside a note

- Just the note text. The menu and name live in the title bar.
- A note's name is its first line of text, until it is renamed from the note's
  menu or the notes list.
- Wherever a name is a label rather than the text itself — a window's title, a
  card, a tab, the panel menu — it is cut to **three words** with an ellipsis. An
  unnamed note is titled by a line of its own text, which can run on for a
  paragraph.
- **The note menu:**
  - **Rename Note** — a small "Rename note" dialog over the note, with Save and
    Cancel. Enter saves.
  - **Change Colour** — a "Note colour" dialog with a swatch for each colour, the
    current one outlined in the accent colour. Clicking a swatch recolours the note
    and closes the dialog; Cancel leaves it as it was.
  - **Set Reminder** — the reminder form, over this note; see Reminders below.
  - **Delete Note** — the same "Delete note?" confirmation as the list. If no
    other window is open, the notes list opens afterwards.
  - **Main Menu** — opens the notes list, or brings it forward. The note stays open.
  - Picking anything, pressing the settings button again, or clicking in the note closes it.
- The note text has no border.
- The note text is ruled like lined paper: evenly spaced dotted lines, one per
  line of text, filling the window whether or not there is text on them.
- Pressing Enter moves the cursor down onto the next line.
- Resizing the window fills the new space with lines.
- Text must sit on the lines, and the lines scroll with the text.

## The other notes, from inside a note

- A round button in a note's **bottom-left corner**, the microphone's twin: the
  same dark disc, with Fleck's own mark on it.
- Clicking it raises the other notes as a **row of cards** across the bottom of
  the note — name and the first lines, on each note's own colour, like its card
  in the list. About two and a half fit, so the one cut off at the edge says
  there are more; scrolling sideways brings in the rest.
- **Clicking a card shows that note in this window.** No window opens or closes:
  the window keeps its place and changes what it holds, and the note being left
  is saved first.
- Notes that already have a window of their own are left out, so no two windows
  can ever hold the same note.
- Clicking in the note puts the cards away, as does the button itself.

## Images in a note

- **Putting one in:** paste it (Ctrl+V), or drag image files onto the note. Either way
  the image lands where the cursor is. Pasting text still pastes text, and a dropped
  file that isn't an image Fleck can show is ignored.
- Drops come through COSMIC's own drag-and-drop, so they work on Wayland; the window
  toolkit's file-drop event is X11-only.
- A picture's dialog has a **maximise** button beside its close button, where a
  window's own buttons sit. It opens the picture in **its own full-screen
  window**, leaving the note the size you left it.
  - Chevrons either side step through the note's pictures, wrapping at the ends.
    They only appear when the note has more than one.
  - Copy and Delete are there too, and Close puts the window away.
- **In the text:** the image shows as its own line — a picture icon and the file
  name — in the note's own colours. It is ordinary text, so it moves with the
  paragraph around it, and cut, paste, undo and search treat it like any other line.
- **Under the note:** a row of thumbnails, in the order the images appear in the text.
  It is only there when the note has images.
- **Opening one:** clicking a thumbnail puts the cursor on that image's line in the
  text and opens the picture over the note, scaled to fit, with **Copy**, **Delete**
  and a close button in the dialog's top-right corner. The dialog has no title: a
  note's image file names are ids, which say nothing.
- **Copying:** **Copy** puts the picture back on the clipboard, ready to paste
  anywhere else.
- **Deleting:** **Delete** removes the image's line from the text and its file from disk.
- **On disk:** images are saved beside the note, in a folder named after it, and the
  note's text holds an ordinary Markdown link (`![](picture.png)`). Notes stay readable
  in any Markdown editor, and deleting a note deletes its images with it.
- **Not doing:** cropping, resizing, or drawing on images. Fleck's editor is plain text,
  so images cannot sit truly between two lines — the line plus its thumbnail is how
  their place is shown.

## Where notes live

- Notes, images and reminders live in `~/.local/share/fleck`, and a note is a plain
  Markdown file you can read without Fleck.
- A **packaged Fleck** (the Flatpak in the COSMIC Store) is sandboxed and keeps its
  own copy under `~/.var/app/io.github.joelebukatobi.Fleck/`. The first time it runs
  it **copies in** the notes of a system install, if there is one, so the list is not
  empty on a fresh install. Nothing is moved or deleted: the install it copied from
  keeps its notes and goes on working, and the two drift apart from then on.

## Dictation

- A round **microphone** button floats over the bottom-right of every note, 16 px in
  from both edges.
- At rest it is a **dark disc with a white microphone on it**, the same on every
  note colour and in both light and dark mode. The note's own colours were tried
  and did not hold: a deeper shade of pale paper is pleasant on yellow and muddy
  on orange. The disc reads as chrome, like the title bar above it. Click it to start recording and it
  turns a steady accent colour; click again to stop, and it fades while the speech is
  turned into text.
- While it listens, a small panel above the button shows what has been said so far,
  refreshed every few seconds and covering the last fifteen seconds. It is a preview
  only; nothing is written to the note until you stop.
- The text lands at the cursor, as if typed, so undo covers it like any other edit.
- Everything happens on this machine: the recording is held in memory, Whisper reads
  it there, and nothing is written out or sent anywhere.
- The first press on a fresh install has a speech model to fetch, about 142 MB. The
  button spins and the panel says **Getting the speech model**; when it arrives the
  recording starts by itself, so one press is still all it takes. The download is the
  only time Fleck uses the network.
- Starting a dictation in another note stops the first, and that recording is dropped
  rather than landing in the wrong note.

## Reminders

- The list window's dropdown switches between **Notes** and **Reminders**; **+** adds
  one of whichever is showing.
- A reminder is its own thing: its own text, an optional description, a date and time,
  and how often it repeats (once, every day, weekdays, every week, every month). It may
  also be about a note.
- The description is a small multi-line box; the repeat choices sit in two columns.
- **Events:** ticking *Is this an event?* adds a **Location**. Untick it and the location
  goes with it. The location and description show on the card and in the notification.
- **Set Reminder** in a note's menu makes a reminder about that note. The form opens
  on the note itself, not on the list: Wayland does not let Fleck raise the list over
  the window you are looking at, so the form comes to you. It opens the form
  with the note already linked.
- A new reminder starts ten minutes ahead, rounded to the next five minutes, and the
  form says how far away the time is ("in 10 minutes"), so a default can't be misread.
- Reminders are listed soonest first, showing when they are due in words ("Today at
  17:00", "Tue at 09:00"), and how often they repeat. One about a note wears that
  note's colour. Clicking one opens it for editing; the trash button deletes it.
- **When one comes due:** a desktop notification, an alarm that sounds for about ten
  seconds, and the note it is about opens.
- A fired one-off stays in the list, marked **Done** with when it fired, below the
  ones still to come and in the theme's own colours. **Clear finished** forgets them. A
  repeating reminder moves to its next occurrence; a one-off is done and goes.
- A reminder missed while Fleck was closed fires as soon as Fleck starts, and a
  repeating one moves to the next occurrence still ahead rather than firing for every
  one it slept through.
- A reminder can only fire if something is running, so **Start Fleck at login** sits
  in Settings. Turned on, Fleck waits in the background after you log in (`fleck
  --background`, no windows) and reminders fire whether or not Fleck is open.
- It is switched on for you the first time you set a reminder, and can be switched
  off again. Installing Fleck never turns it on: a notes app should not add a login
  process for someone who never asked for a reminder.
- Turning it on writes an autostart entry; turning it off removes it.
- Reminders live in `~/.local/share/fleck/reminders.toml`.

## Look

- Mostly theme defaults for now; the full design pass comes later.
- Working in multiples of 8.
- Notes list sizes, fixed rather than following COSMIC's roundness setting:
  - Content panel: 8 px padding on all four sides.
  - Search bar: 8 px padding left and right, 4 px corner radius.
  - Cards: 4 px corner radius, 8 px between cards.
  - Card heading: a darker strip across the top of the card, edge to edge, with
    the title on the left and the delete icon on the right of the same row.
    8 px padding inside it. Darker is derived from the card's theme colour.
  - 8 px between the heading strip and the card's content.
  - Card content (preview and time): 8 px padding, including top and bottom.
  - The delete icon is 8 px from the
    card's right edge, in line with the search bar's magnifier.
  - The delete icon shows no background, at rest or on hover. On hover the trash
    fills in solid in a deep red (#C01C28), the same in light and dark mode.
  - Hovering a card lightens it slightly; pressing darkens it slightly. The card
    itself is the clickable surface, so the effect lines up with its edges.
  - Scrollbars are slim until the mouse is over them, then widen a little: 4 px
    at rest, 6 px hovered, in a lane that never changes width so nothing shifts.
    The same bar is used by the notes list, a note's text and a note's thumbnail
    row, so a scrollbar looks the same wherever it turns up.
  - The scrollbar thumb runs the full height of the list, with no inset at the
    top or bottom.
  - At least 4 px between the cards and the scrollbar at its widest. With no
    scrollbar, cards run full width, lined up with the search bar.
  - A note's text stops 8 px short of its scrollbar, so a long line never reads
    as running into the bar. The ruled lines behind the text still span the
    full width.

## Closing and quitting

- **Closing every window does not quit Fleck.** It keeps running with nothing on
  screen: the panel icon stays, reminders keep firing, and clicking the icon
  brings the list back. What was open is recorded and every edit written out, so
  nothing is lost either way.
- **Quit, from the applet's menu, ends it.** The process stops, the panel icon
  goes with it, and reminders stop until Fleck runs again.

## Panel applet

- An icon in the COSMIC top panel while Fleck is running: `fleck --applet`, the
  same program as the app, not a separate binary. It is an indicator, not a
  launcher - no Fleck, no icon - so Fleck itself is started from the app library.
  The applet watches the session bus, where Fleck owns its name exactly while it
  is up.
- **Clicking it opens Fleck's window** — the full notes list, the same as
  launching Fleck from the app library. If Fleck isn't running, this starts it.
- **Right-clicking it opens a menu**, in this order:
  - **Open Fleck** — the same as a left-click, so the menu lists everything the
    applet can do.
  - **Add Note** — makes a note and opens it.
  - **Show notes** / **Hide notes** — which one it offers depends on whether
    anything is on screen. Hiding puts every open note away; showing brings back
    the ones that were put away, not every note Fleck has.
  - **The five most recent notes, by name** — picking one brings that note up.
  - **Quit** — closes Fleck. The applet stays in the panel.
- Only the five most recently edited notes are listed: the menu is a way back to
  what you were just doing, not a second notes list.
- The menu is built from what Fleck reports when you right-click, so it never
  rearranges itself under the pointer.
- Opening Fleck's window, from either button, asks the compositor for an
  activation token and hands it
  to the running Fleck, which is what lets the window come forward. Without one,
  Wayland leaves it wherever it was in the stack.

## Dialogs

- Dialogs over the notes list are 75% of the list window's width.
- The list behind a dialog is not dimmed or blurred.
- Dialogs are modal: clicking outside does not dismiss them, as in other COSMIC apps.
  Escape closes a dialog, and a note's Settings menu.

## Icons

- Fleck uses its own bundled icons from **Iconoir** (MIT), not the system icon theme,
  so they look the same whatever COSMIC's icon theme is set to.
- **Stroke 2** nowhere: the only stroked icons are Iconoir's, at 1.5.
- **Stroke 1.5** for `search` and `trash` (delete).
- Icons follow the theme's text colour, so they work in light and dark mode.
- **Fleck's own icon** is drawn, not borrowed: a note with one corner folded and a
  single cyan fleck on it. The colour version (yellow paper, 128 px) is the app icon
  in the launcher and the app library; the monochrome 16 px version is the panel
  applet's icon and is tinted by COSMIC like any symbolic icon.

