# Checking the feature

**Tests**: `npm run check` and `npm test` in `web/`.

**On the owner's Mac**, in Safari on the dev demo (`./dev-site.sh` from the `next` worktree):

1. With only the readout added, reload a few times and note "Part shown after". This is the figure from before.
2. With the change in, do the same. It should be about 0.8 s less.
3. Watch the part arrive: a soft fade, already at its height, no flash. Look at its shadow in particular.
4. The light on the mat leaves as the part arrives.
5. Equipment tab: the part inside the printer arrives the same way.
6. Settings, "No animations": the part is simply there. "Reduce motion": the light doesn't pulse.
7. Switch scenes, open and close a project, and come back from another tab: the part is there each time.

**Times** (SC-001 to SC-004): the rig described in [research.md](./research.md), section 2, at least 5 loads for each case, one
at a time. The medians have to be at or under the targets.

**Same finished picture** (SC-005): the final frame of the same model before and after, compared pixel by pixel.

**The desk isn't later** (SC-006): the time until the printer panel shows, before and after, from the same runs.

**Without a print**: no WebGPU device is asked for on the Filament tab.
