// What's offered when a project or a file is chosen by typing.
import { searchWords, stem } from "../lib/format";
import type { PrintRun, Project } from "../types";
import { nameOf, placeOf } from "./groups";

export interface Choice {
  id: string;
  name: string;
  /** What tells it from others with that name. */
  about: string;
}

export const MOST = 6;

/** Projects, in the order they come in. */
export const projectChoices = (projects: Project[]): Choice[] =>
  projects.map(({ id }) => ({ id, name: nameOf(id), about: placeOf(id) }));

/** The parts of a name that say something. A plate's number doesn't. */
const partsOf = (name: string) =>
  new Set(
    name
      .toLowerCase()
      .replace(/_plate_?\d+|\.\w+$/g, "")
      .split(/[^\p{L}\p{N}]+/u)
      .filter(part => part.length > 1),
  );

/** The files a print can have been, the likeliest first: by words in its name, then the last one changed before it. */
export function fileChoices(projects: Project[], run: Pick<PrintRun, "name" | "started">): Choice[] {
  const words = partsOf(run.name);
  return projects
    .flatMap(p =>
      p.pieces
        .flatMap(piece => piece.files)
        .map(f => {
          const shared = partsOf(f.name + " " + nameOf(p.id)).intersection(words).size;
          const choice = {
            id: f.path,
            name: stem(f.name),
            about: [nameOf(p.id), placeOf(p.id)].filter(Boolean).join(", "),
          };
          return { choice, shared, late: f.mtime > run.started, mtime: f.mtime };
        }),
    )
    .sort((a, b) => b.shared - a.shared || Number(a.late) - Number(b.late) || b.mtime - a.mtime)
    .map(({ choice }) => choice);
}

/** Those with every typed word in them, and first the ones whose name starts like that. */
export function matching(choices: Choice[], typed: string) {
  const words = searchWords(typed);
  if (!words.length) return choices.slice(0, MOST);
  const found = choices.filter(({ name, about }) => {
    const text = `${name} ${about}`.toLowerCase();
    return words.every(word => text.includes(word));
  });
  const starts = (choice: Choice) => Number(choice.name.toLowerCase().startsWith(words[0]));
  return found.sort((a, b) => starts(b) - starts(a)).slice(0, MOST);
}
