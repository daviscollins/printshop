"""
Puts what the new server answered in web/src/types.check.ts, so that `npm run check` says where it isn't what
web/src/types.ts says. Only one of each form is kept, or it'd be the same few things thousands of times.
"""

import json
import re

from container import ROOT

FILE = ROOT / "web/src/types.check.ts"
# What the page says it gets. Those in braces have no name there.
TYPES = {
    "GET /api/state": "ServerState",
    "GET /api/projects": "ProjectList | { same: true }",
    "GET /api/usage": "Usage",
    "GET /api/catalog": "CatalogColor",  # a list, as are guests
    "GET /api/guests": "Guest",
    "GET /api/setup": "SetupView",
    "GET /api/updates": "UpdatesView",
    "POST /api/updates/check": "UpdatesView",
    "POST /api/updates/install": "{ id: string }",
    "POST /api/order/read": "Reading",
    "POST /api/order/add": "{ added: number; parts: number; wishes: number }",
    "POST /api/order/arrived": "{ arrived: number }",
    "POST /api/project/edit": "{ id: string }",
    "POST /api/project/link": "{ url: string }",
    "POST /api/guest/new": "{ url: string }",
    "POST /api/setup/printer": "{ printer: string; connected?: boolean; problem?: string; mismatch?: ModelId }",
    "POST /api/setup/printer/hours": "{ saved: boolean; known?: number }",
    "POST /api/setup/bambu/login": "{ spools: number | null }",
    "POST /api/spool/finish": "{ more: number; coming: number }",
}
LISTS = ("GET /api/catalog", "GET /api/guests")
HEAD = '''// Made by compare/run.py: what the server answered, which has to be what types.ts says.
import type {
  CatalogColor,
  Guest,
  ModelId,
  ProjectList,
  ServerState,
  SetupView,
  UpdatesView,
  Usage,
} from "./types";
import type { Reading } from "./orders/order";

/** Fields that the page doesn't know are fine, so this isn't a plain `: Type`, which would turn them down. */
const are = <Type,>() => <const Answers extends Type[]>(answers: Answers) => answers;

'''


def form(value):
    """The same for two values that TypeScript can't tell apart. Short words are kept: they may be one of a few."""
    if isinstance(value, dict):
        return tuple(sorted((key if re.fullmatch(r"[a-z][a-z_A-Z]*", key) else "", form(item)) for key, item in value.items()))
    if isinstance(value, list):
        return ("list", *sorted({repr(form(item)) for item in value}))
    if isinstance(value, str):
        return value if re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9 -]{0,11}|", value) and not re.search(r"\d{3}|[0-9a-f]{8}", value) else "text"
    return "null" if value is None else type(value).__name__.replace("float", "int")


def one_of_each(value):
    """Lists and what goes by an id, with only one of each form."""
    if isinstance(value, dict):
        named = {key: one_of_each(item) for key, item in value.items()}
        if all(re.fullmatch(r"[a-z][a-z_A-Z]*", key) for key in named):
            return named
        return dict({form((not re.fullmatch(r"[a-z][a-z_A-Z]*", key), item)): (key, item) for key, item in named.items()}.values())
    if isinstance(value, list):
        if all(isinstance(item, dict) for item in value):
            return list({form(item): item for item in map(one_of_each, value)}.values())
        return [one_of_each(item) for item in value]
    return value


def write(answers):
    """`answers` is [(route, body)]."""
    found = {}
    for route, body in answers:
        if route in TYPES:
            for one in body if route in LISTS else [body]:
                one = one_of_each(one)
                found.setdefault(route, {})[form(one)] = one
    text = HEAD
    for number, route in enumerate(sorted(found)):
        kept = json.dumps(list(found[route].values()), ensure_ascii=False, indent=1)
        text += f"// {route}\nexport const answers{number} = are<{TYPES[route]}>()({kept});\n\n"
    FILE.write_text(text)
    return sorted(TYPES.keys() - found.keys())
