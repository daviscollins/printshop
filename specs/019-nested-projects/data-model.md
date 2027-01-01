# Data model: Projects in Folders of Folders

## Project

| Field | Meaning |
|---|---|
| `id` | Its path from 3D Prints, one to five names with `/` between. At the top it's the folder's name, as today |
| `secret` | Hidden from guests, worked out as in [research.md](./research.md), section 6 |
| `hidden_by` | Why, when it isn't its own `project.json`: the id of the project it's inside, or `"moved"`. `""` otherwise. Owner only |

Everything else is as today. Names of files inside it, and the keys under `files` in its `project.json`, are relative to it.

The server doesn't send a name or a group: the page takes them from `id`.

## Group

Made on the page from the ids it has, and saved nowhere.

| Field | Meaning |
|---|---|
| `id` | A path that at least one project is inside |
| `count` | Projects inside it, at every depth |
| `printing` | Something inside it is printing |
| place in the order | Where its foremost project would be |

A path is a project or a group, never both.

## What's remembered: `data/places.json`

New. One entry for every model file that printshop has seen, so that it can be followed.

```json
{
  "files": {
    "Gifts/For Leo/Hilda/hilda_v1.3mf": {"size": 48213, "mtime": 1798675200.5, "seen": 1798761600.0}
  },
  "projects": {
    "Gifts/For Leo/Hilda": {"notes": "9a0364b9e99bb480dd25e1f0284c8555", "secret": true}
  }
}
```

- `seen` is when the file was first seen **at this path**.
- `notes` is a fingerprint of the project's `project.json`, or `""` without one.
- `secret` is there only when the project was hidden from guests.
- A file that's gone keeps its entry only while something still names its path: earlier saves, or a print matched by hand.
- Paths are written as they are on the disk, like the keys in `saves.json`.
- A file that can't be read is set aside like the other data files, and built again. Nothing is followed on that run.

An older printshop doesn't read it.

## Settings

`move_projects` (bool, false) in `data/settings.json`: whether the page may move a project to another group.

## What the page is sent

In `/api/projects`, besides `hidden_by` above:

| Field | Meaning |
|---|---|
| `deep` | Folders with models that are too deep to show. Empty for guests |

In `/api/usage`, each line gets `project`: the id of the project its file is in, or `""`. Guests get it blank wherever the file's name
is blank. The settings in `/api/state` get `move_projects`.
