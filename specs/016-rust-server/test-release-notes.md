# Notes for the Test Release

What goes on GitHub with `v1.7.0-test.1`, as a pre-release. Change the number for a later one.

---

This is a test release: the same printshop, with its server rewritten in Rust. The page looks and works as before, and nobody is offered this
as an update. If you'd rather wait, the next ordinary release will have it.

## Installing

Your data stays where it is, and 1.6.2 can go on with it afterwards. A copy first is still a good idea. In your printshop folder:

```sh
cp -Rp data data-before-the-test
```

```sh
git fetch origin tag v1.7.0-test.1 && git checkout v1.7.0-test.1 && ./setup.sh
```

It normally downloads what it needs. If it can't, it compiles the server on your computer, which needs 2 GB of free memory, 2 GB of free disk
space and some patience: a recent Mac takes about a minute, and a small computer such as a Raspberry Pi much longer.

## Going back

At any time, with everything you changed in the meantime:

```sh
git checkout main && ./setup.sh
```

If something is missing after that, `data-before-the-test` has it as it was.

## What to try

Use it as you always do. These are worth a look:

- **Your printer**: it connects, and what's loaded and how much is left are right. After a whole print, the filament used is too.
- **Your Bambu account**, if you connected it: past prints and spools still come in.
- **Your projects**: they're all there, and models open in 3D.
- **From away and for guests**, if you have a public address: signing in with a passkey, and an invitation.

**Not tried on a real one yet**: the X2D, H3C, P3C, P1S, A1 and A1 mini, the AMS, AMS HT, AMS lite and the ones built into an H3C or P3C, and
two printers at once. If you have any of these, your report helps most, also when everything works.

## Reporting

[Open an issue](https://github.com/daviscollins/printshop/issues) with "1.7.0-test.1" in its title, and say:

- your printer and AMS, and what computer printshop runs on
- what you did, what happened, and whether 1.6.2 does it right
- whether it downloaded or compiled, and how long that took
- the last lines of the log, which this shows:

```sh
docker compose logs --tail 50 printshop
```

Read them before you post them. Leave out your access code, serial number, addresses and email.
