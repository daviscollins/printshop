# Checking the feature

Tests: `npm run check` and `npm test` in `web/`; the server tests as PRINTSHOP.md shows.

On the dev demo (`./dev-site.sh` from the `next` worktree), which needs made-up data for each of these:

Start each from the demo's scenario picker, and check the real build has no picker.

1. A roll under 30 g feeding the running print shows the subtle chicken sign on its shelf and on the job; a full one doesn't. At 0 g and still printing it turns into the magic one.
   While any print runs, the AMS at the top marks the slot in use, and the mark moves with a color change.
2. The print finishing adds one to the tally; reloading doesn't add another.
3. A roll at 0 g that isn't feeding asks. "Finished" moves it under Finished with today's date and says what's left or
   coming. "Some left" takes a weight and it stays.
4. Reopen puts it back.
5. The usage section on the Filament tab: month totals, material, color, project, Unknown, and costs with the setting on.
6. As a guest: no costs, no secret names. With "hide from guests" on, no section and `/api/usage` refuses.
7. Narrow, wide and both folded layouts; reduce motion and no animations.

Only real hardware can show: the history's split, `tray_now`, how a run-out reads, and whether a running task is listed.
