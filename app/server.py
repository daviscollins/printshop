#!/usr/bin/env python3
"""
printshop: a filament and print library for a Bambu Lab printer.

  python server.py            serves the page
  python server.py passkey    makes a link for adding a passkey (passkey.sh)

It reads from the printer, over the home network, and from the Bambu account, and never writes to either.
"""

import sys

from printshop import web
from printshop.accessories import Accessories
from printshop.auth import Auth, run_command
from printshop.bambu import BambuAccount
from printshop.common import log, plural
from printshop.config import BUILT_PAGE, DATA, PORT, PRINTS, PUBLIC_HOST, UPDATES
from printshop.ideas import Ideas
from printshop.library import Library
from printshop.maintenance import Maintenance, correct_model
from printshop.order_import import OrderImport
from printshop.printer import Printer
from printshop.printers import Printers
from printshop.projects import Projects
from printshop.settings import Settings
from printshop.setup_wizard import Setup
from printshop.state import Shop
from printshop.updates import Updates


def serve(auth):
    setup = Setup(DATA)
    setup.migrate()  # before anything else writes to the data folder
    library = Library(DATA)
    accessories = Accessories(library)
    projects = Projects(PRINTS, DATA)
    care = Maintenance(DATA)
    settings = Settings(DATA)
    printers = Printers(DATA, lambda printer: Printer(DATA, library, accessories, projects, care, settings, printer))
    account = BambuAccount(DATA, library, care, Ideas(DATA, projects))
    account.printers = setup.printers.all
    setup.sync_soon = account.sync_soon
    accessories.model = setup.model
    accessories.models = lambda: [setup.model(entry["id"]) for entry in setup.printers.all()]

    def model_changed(printer, model, before):
        care.use(model, printer)
        accessories.swap_printer(model, before, printer)

    setup.model_changed = model_changed
    setup.ams_picked = lambda printer, ams, before: accessories.pick_ams(ams, before, printer)
    setup.corrected = lambda printer, model, before: correct_model(care, projects.prints, model, before, printer)
    def removed(printer):
        accessories.put_away(printer)
        projects.prints.give_up(printer)

    setup.removed, setup.came_back = removed, accessories.take_back

    def printer_saved(printer):
        care.claim_reading(printer, setup.saved(printer).get("serial"), setup.model(printer))
        printers.saved(printer)

    setup.status_found, setup.printer_saved = printers.seed, printer_saved
    for entry in setup.printers.all():
        care.use(setup.model(entry["id"]), entry["id"])
    updates = Updates(DATA, BUILT_PAGE, lambda: settings.view()["check_updates"], UPDATES)
    for thread in (projects, account, updates):
        thread.start()
    printers.refresh()
    log(f"printshop on :{PORT}, {plural(len(library.spools), 'spool')}")
    shop = Shop(
        library=library,
        accessories=accessories,
        order_import=OrderImport(library, accessories),
        printers=printers,
        account=account,
        projects=projects,
        care=care,
        auth=auth,
        settings=settings,
        setup=setup,
        updates=updates,
    )
    web.serve(shop, PORT)


def main():
    command, *arguments = sys.argv[1:] or ["serve"]
    DATA.mkdir(parents=True, exist_ok=True)
    auth = Auth(DATA, PUBLIC_HOST)
    if command == "serve":
        serve(auth)
    elif command == "passkey":
        run_command(auth, arguments)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
