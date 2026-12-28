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
from printshop.config import DATA, PORT, PRINTS, PUBLIC_HOST
from printshop.ideas import Ideas
from printshop.library import Library
from printshop.maintenance import Maintenance, correct_model
from printshop.order_import import OrderImport
from printshop.printer import Printer
from printshop.projects import Projects
from printshop.settings import Settings
from printshop.setup_wizard import Setup
from printshop.state import Shop


def serve(auth):
    setup = Setup(DATA)
    setup.migrate()  # before anything else writes to the data folder
    library = Library(DATA)
    accessories = Accessories(library)
    projects = Projects(PRINTS, DATA)
    care = Maintenance(DATA)
    settings = Settings(DATA)
    printer = Printer(DATA, library, accessories, projects, care, settings)
    account = BambuAccount(DATA, library, care, Ideas(DATA, projects))
    setup.sync_soon = account.sync_soon
    accessories.model = setup.model

    def model_changed(model, before):
        care.use(model)
        accessories.swap_printer(model, before)

    setup.model_changed = model_changed
    setup.corrected = lambda model, before: correct_model(care, projects.prints, model, before)
    setup.ams_picked = accessories.pick_ams
    setup.status_found = printer.seed
    care.use(setup.model())
    for thread in (projects, printer, account):
        thread.start()
    log(f"printshop on :{PORT}, {plural(len(library.spools), 'spool')}")
    shop = Shop(
        library=library,
        accessories=accessories,
        order_import=OrderImport(library, accessories),
        printer=printer,
        account=account,
        projects=projects,
        care=care,
        auth=auth,
        settings=settings,
        setup=setup,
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
