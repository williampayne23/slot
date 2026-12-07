# Settings Explained

Tap <kbd>MENU</kbd> on the shelf to open settings. 

All settings save as soon as you change an option.

## Shelf

| Setting | Choices | Default | Does |
| --- | --- | --- | --- |
| Theme | Dark, Light | Dark | The look of the shelf and menus |
| Wallpaper | None, Random, Per Shelf, any file in `Wallpapers/` | Slot | What's behind the shelf |
| Wallpaper Tint | Off, 25%, 45%, 65% | Off | Darkens the wallpaper so carts stand out. Hidden for None |
| Shelf Mode | All, Collections | All | Collections hides the system shelves and puts your [collections](collections.md) in the row |
| Recents | Show, Hide | Hide | A shelf of your last 10 games |
| Game Titles | Show, Hide | Hide | Shows the name of the cart you're on |
| Screen Time | opens a page | Off | A daily limit on play, behind a PIN, see [Screen Time](#screen-time) |

Random picks a different wallpaper each boot.

The `Per Shelf` option gives each shelf its own wallpaper, see [Wallpapers](customizing.md#wallpapers).

### Screen Time

Screen Time gives a kid so much play a day and puts the game away when it runs out.

The first time you open it you choose a 4 digit PIN, twice. After that the page asks for the PIN.

| Setting | Choices | Default | Does |
| --- | --- | --- | --- |
| Screen Time | Off, On | Off | Turns the limit on |
| School Days | 15 min to 3 h, No Limit | 1 h | Play allowed on Monday to Friday |
| Weekends | 15 min to 3 h, No Limit | 2 h | Play allowed on Saturday and Sunday |
| More Time Today | +15 min, +30 min, +1 h, No Limit Today | | <kbd>A</kbd> gives it. Only shows while Screen Time is on |
| Change PIN | | | Choose a new PIN |

Only time in a game counts. The shelf, the menus and a paused game don't.

While Screen Time is on:

- The shelf shows an hourglass and the play left today, next to the clock.
- A game says when 5 minutes and 1 minute are left.
- When time runs out the game pauses on a Time's up card. <kbd>A</kbd>, or leaving it for 10 seconds, saves the game
  and goes back to the shelf. <kbd>X</kbd> asks for the PIN and lets a grown-up give more time, and the game carries on.
- Games won't start again until tomorrow. The day starts over at midnight.
- Date & Time asks for the PIN, so the clock can't be moved on to the next day.

Forgot the PIN? Put the card in a computer and delete `Config/screentime.conf`. That also means the PIN only keeps
a kid out of the settings on the device; it isn't a lock on the card.

## Gameplay

| Setting | Choices | Default | Does |
| --- | --- | --- | --- |
| Fast Forward | Off, 1.5x, 2x, 3x, 4x, 6x | 6x | The top speed when fast-forwarding |
| Fast Forward Sound | On, Off | Off | Sound while fast-forwarding |
| Rewind | On, Off | On | Hold <kbd>L2</kbd> to go back |
| Rumble | On, Off | On | For games with a rumble pak |
| Left Stick as D-Pad | On, Off | On | Only on devices with a left stick |
| Resume on Insert | On, Off | On | Inserting a cart picks up where you left off |
| Resume on Power On | On, Off | On | Powering on mid-game picks up where you left off |

## Controls

See [Controls](controls.md).

## Screen

### General

| Setting | Choices | Default |
| --- | --- | --- |
| Brightness | 0 to 9 | 5 |
| Blue Light | Off, 1 to 9 | Off |
| Saturation | Off, 1 to 9 | Off |
| Contrast | Off, 1 to 9 | Off |

### Game Boy Advance, Game Boy Color and Game Boy

Each system has its own page.

| Setting | Choices | Default |
| --- | --- | --- |
| Shader | GBA: Off, LCD, Grid, Dot, Shimmerless (4:3 devices only). GB and GBC: Off, LCD, Grid, Simpletex, Shimmerless | Grid on GBA, Simpletex on GB and GBC |
| Overlay | Off, your own. Only shows when you have one | Off |
| Color Correction | On, Off | Off |
| Frame Blending | Off, Mix, Ghosting | Off |
| Palette | Game Boy only. Auto, then 48 palettes | Auto |
| Bezel | None, Default, AGS-102, your own | AGS-102 on 640×480 devices, None elsewhere |
| Scale | GBA: Fit, Integer, Full Screen. GB and GBC: SP Screen, Integer, Fit | Fit on GBA, SP Screen on GB and GBC |
| Stretch | GB and GBC only. Classic, Full Screen | Classic |

See [The Screen](screen.md) for what Overlay, Scale, Stretch, Frame Blending, Saturation and Contrast do.

## Tools

| Setting | Does |
| --- | --- |
| Gamebit | See [Gamebit](gamebit.md) |
| RomM | Pairs slot with your RomM server |
| Fetch Missing Art | Downloads labels for carts that have none |

All three need Wi-Fi.

## System

| Setting | Choices | Default | Does |
| --- | --- | --- | --- |
| Wi-Fi | | | Turns Wi-Fi on or off and picks a network |
| Date & Time | | | Sets the clock, your city and 12 or 24-hour time |
| Nickname | Up to 29 letters | The device's name | The name other players see when you host a link |
| Lid Power Off | 1, 3, 5, 10, 15, 30 min | 3 min | How long slot sleeps before powering off |
| Battery Display | Both, Icon, Percentage | Both | Whether the battery shows as an icon, a percentage or both |
| Check for Updates | | | Downloads and installs a new version of slot |
| About | | | Your device's sticker, with the version of slot and more. Press <kbd>X</kbd> to restart |

## The in-game menu

Tap <kbd>MENU</kbd> while playing for Resume, States, Screenshots, Settings and Exit Game.

Settings while in-game has the Screen and Gameplay pages for the system you're playing, and the In-Game controls. Shortcuts and shelf keys can only be customized from settings accessed from the shelf.
