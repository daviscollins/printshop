printshop can now **tell you when there's an update and install it for you**, your spools look **much closer to the real thing**, and a printer that was in use before printshop can **start with the hours it already has**.

## New

- **Updates from the page.** printshop looks for a new release once a day and says "Update available" at the bottom of the page, with what's new. If you allow it, you can install it there too. If the new version doesn't start, the old one is put back by itself. Nothing is ever installed without your click.
- **Filament that looks like it does.** Open a spool to see and change all of its colors, not just the first. Color shifts, gradients, glitter, marble and metal are each drawn their own way, and glow in the dark filament glows. For other brands you choose the finish, glitter, specks and more. What you change goes for every spool of that filament, and you can always go back to Bambu's colors.
- **Hours your printer already had.** Type the total from its screen at the end of setup, or later in Settings, and the hour meter counts on from there. Thank you @julz24 for the idea ([#2](https://github.com/daviscollins/printshop/issues/2)).

## Better

- Brand, material and Bambu's colors are picked from lists on a spool's card, so there's less to type.
- "Contains magic filament" on a project now has a wand, and the project says what it means: the spool read 0 g, and the print finished anyway.
- An idea moves to "In progress" once you print it.
- Loose tools on the desk stay clear of everything you use.
- Setup talks about the computer it runs on, Mac or Linux.

## Fixed

- **New installations work right away.** Every release now contains the finished page, so there's nothing to build. Thank you @loranger for reporting it ([#3](https://github.com/daviscollins/printshop/issues/3)), and for writing a fix for it too ([#4](https://github.com/daviscollins/printshop/pull/4)). Putting the page in the release made the extra step unnecessary, but the code was a real help.

## Good to know

- **Glitter and speck colors are a best guess.** Bambu doesn't list them. If yours look different, change them on the spool's card, and please [open an issue](https://github.com/daviscollins/printshop/issues) so everyone gets the right ones.
- **Installing updates from the page is in beta on Linux**, where it needs systemd.

## Updating

This is the last update you have to do by hand. In printshop's folder:

```sh
git pull
./setup.sh
```

Setup asks once whether the page may install updates. You can change your answer later with `UPDATES=1 ./setup.sh` or `UPDATES=0 ./setup.sh`.

**Everything that changed:** [v1.5.0...v1.6.0](https://github.com/daviscollins/printshop/compare/v1.5.0...v1.6.0)
