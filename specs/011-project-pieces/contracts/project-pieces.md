# Contract: Pieces

Both are for the owner only, like every change. Errors come back as they do elsewhere, in words the page can show.

## `POST /api/project/piece` (new)

`path` is any model file in the project, and exactly one of the others goes with it.

| Body | Does |
|---|---|
| `{path, join: "<path of another file>"}` | Puts the file in the piece that the other file is in |
| `{path, alone: true}` | Makes the file a piece of its own, named after the file, or with a number after it if that name is taken |
| `{path, name: "<new name>"}` | Renames the file's piece. With the name of another piece, the two become one. |

- `join` names a file and not a piece, so a piece renamed meanwhile is still found.
- Records `part` for every file of the pieces it touches, and sets the marks as in
  [data-model.md](../data-model.md#marks), in one write.
- **Refused, with nothing written**: a file that's gone or isn't a model, two files in different projects, an empty name, none
  or several of `join`, `alone` and `name`, and a `project.json` that can't be read.
- Joining the piece it's already in, or being alone already, changes nothing.

Answers `{"ok": true}`. The page then loads the projects again, as after any change.

## `POST /api/project/file` (changed)

| Field | Now |
|---|---|
| `current` | `true` marks the file and takes the mark off the others in its piece. `false` takes it off. |
| `siblings` | Gone. The server finds the piece itself. |
| `part` | Gone. Use the route above. |
| `note`, `result` | As before |

## Projects data (changed)

As in [data-model.md](../data-model.md#what-the-page-gets). Guests get the same, without secret projects, and none of the
fields says anything that `parts` didn't.
