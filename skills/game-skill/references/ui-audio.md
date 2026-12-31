# 7 Interface and sound

## Interface

- Design at 320x568 first, then 390x844, 844x390 and 1024x768. Dialogs scroll inside; they are never cut off.
- Touch targets are 44 pt or larger, even when the picture is smaller. Respect the safe area (`DisplayServer.get_display_safe_area`).
- One button style and one size per role, in a shared theme. Screens do not invent their own.
- The world is the interface: if a door can be tapped, do not add a "door" button.
- Actions in reach of the right thumb, status at the top, at most four permanent buttons.
- Show state on the thing itself: a ring that fills, a red number, a dimmed icon with the reason.
- Text contrast 4.5:1 or more. Never by colour alone.
- Real text in the longest language. Test accents and line breaks with the actual font.
- Gamepad: a visible focus, every control reachable, B never quits.
- Every press answers within 100 ms with movement and sound.

Check by machine: walk the visible controls and fail on any that is under 44 pt, outside the safe area, or overlaps another. Run it at each size above.

## Sound

**One owner** (an autoload). Scenes ask for sounds by name; they do not create players.

- Buses: Master, Music, Sfx, Ambient, Voice. Save volumes per bus.
- One music track at a time. Fade out 0.8 s, in 1.2 s. Asking for the current track does nothing.
- Pool about 12 players. Per sound: at most 2 at once, 60 ms apart. This prevents the ear-splitting stack when 30 coins drop.
- Vary pitch by 5% and volume by 2 dB on repeated sounds.
- Lower music to about 35% under speech.
- Pause on focus loss; stop scheduled sounds when leaving a scene.
- Loudness about -16 LUFS on phones, peaks under -1 dB. Mono for short effects.
- If you can see it happen, you should hear it. If you hear it, it should be on the contact frame.

Web: nothing plays before the first touch, and effects behave differently; see [web](web.md).

## Done when

The size check passes at all four sizes, and the game is understandable with the sound off and pleasant with it on.
