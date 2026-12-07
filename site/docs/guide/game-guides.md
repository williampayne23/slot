# Game Guides

## Adding a guide

Put a `.txt` file in the `Guides/` folder for the system, named the same as the game:

| Game                    | Guide                    |
|-------------------------|--------------------------|
| `Games/GBA/Pokemon Emerald.gba` | `Guides/GBA/Pokemon Emerald.txt` |

## Opening a guide

Open the in-game menu and pick Guide. The row only shows up if the game has a guide.

You can also set a Guide shortcut under Controls. This is unbound by default.

## Reading

| Button                          | Does         |
|---------------------------------|--------------|
| Up and Down                     | Scroll       |
| Left and Right                  | Pan          |
| <kbd>L1</kbd> and <kbd>R1</kbd> | Page         |
| <kbd>A</kbd> and <kbd>B</kbd>   | Zoom in, out |
| <kbd>X</kbd>                    | Wrap         |
| <kbd>START</kbd>                | Chapters     |
| <kbd>L2</kbd> and <kbd>R2</kbd> | Previous and next chapter |
| <kbd>MENU</kbd>                 | Help         |
| <kbd>Y</kbd>                    | Close        |

## Chapters

Lines that start with `#`, `##` or `###` followed by a space are chapter headings, as in Markdown. Press <kbd>START</kbd> for the list of them, pick one and press <kbd>A</kbd> to jump there. <kbd>L2</kbd> and <kbd>R2</kbd> step back and forward a chapter at a time. A guide with no headings has no list.

A guide opens at the largest size that shows 80 columns. Each guide remembers your place, size and wrap setting.

## Cheats

Put a RetroArch `.cht` file in `Cheats/` under the system's folder, named like the game:

```
Cheats/GBA/Pokemon - Emerald Version (U).cht
```

While playing, open the menu and pick **Cheats**. <kbd>A</kbd> or left and right turns a cheat on or off, and
<kbd>B</kbd> goes back. slot remembers what you left on and turns it on again the next time you play that game.

- Cheats work on the mGBA and Gambatte cores. A game set to gpSP has no Cheats row.
- Cheats are turned off while you are linked with another player.
- Many codes only work on one version of a game, and some need a Master Code turned on with them.
