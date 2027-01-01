# Contract: requests and addresses

No new routes. Who may ask for each stays as it is.

## Requests that change

| Request | Change |
|---|---|
| `POST /api/project/new` | Takes `group`: `""` or missing for the top, or a folder's path. With `new_group`, a folder of that name is made in `group`, and the project in it. Answers `{"id": <path>}` |
| `POST /api/project/edit` | With `group` (and perhaps `new_group`), moves the project there. Refused while `move_projects` is off. `name` renames it where it is. Answers `{"id": <path>}` |
| `POST /api/settings` | Takes `move_projects` |
| `project` in any request | A project's path |

A `group` is refused when it isn't the top or a group, or when the project would end up too deep. A move is also refused when the
target has something of that name, or is the project itself or inside it. Inside a group, neither a project nor a new group may be named like a part folder, since that would make the group a
project. Nothing is changed when a request is refused.

## Addresses

| Address | Shows |
|---|---|
| `/projects` | The tab |
| `/projects/Floppy-eggs` | A project or a group at the top, as today |
| `/projects/Gifts/For-Leo/Hilda` | A project or a group further down |
| `/projects/Gifts/Lid~2` | The second of two folders side by side that look the same in an address |

The server sends the page for any of them. The page finds what an address means among what this visitor was sent, and shows the tab
when there's nothing by that name.
