"""
Starts these programs again inside a container that has both servers. It has no network but its own, so nothing here can
reach a real printer, Bambu or GitHub.
"""

import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ANSWERS = ROOT / "web/src/types.check.ts"  # see types_check.py


def is_inside():
    return "COMPARING" in os.environ


def go_inside(server=True):
    """Returns only inside the container. `server` says whether the new server is needed, which has to be compiled."""
    if is_inside():
        return
    # Names of their own, so that an installation on this computer keeps its images
    build("printshop-compare:today", "docker")
    if server:
        build("printshop-compare:new", "server")
        build("printshop-compare:both", "-", input=BOTH)
    image = f"printshop-compare:{'both' if server else 'today'}"
    commit = subprocess.run(["git", "log", "-1", "--format=%h", "--", "app", "tests"], cwd=ROOT, check=True, capture_output=True, text=True)
    command = ["docker", "run", "--rm", "--init", "--network", "none", "--cap-drop", "ALL", "--cap-add", "NET_ADMIN"]
    command += ["--tmpfs", "/tmp:exec", "-v", f"{ROOT}:/src", "-w", "/src", "-e", "COMPARING=1", "-e", "TZ=America/New_York"]
    command += ["-e", "PYTHONDONTWRITEBYTECODE=1", "-e", f"MADE_FROM={commit.stdout.strip()}"]
    # On Linux the container can only write what everyone may
    ANSWERS.touch()
    ANSWERS.chmod(0o666)
    sys.exit(subprocess.run([*command, image, "python", *sys.argv]).returncode)


def build(name, folder, **how):
    subprocess.run(["docker", "build", "-q", "-t", name, folder], cwd=ROOT, check=True, stdout=subprocess.DEVNULL, **how)


BOTH = b"""FROM printshop-compare:new AS new
FROM printshop-compare:today
COPY --from=new /usr/local/bin/printshop /usr/local/bin/printshop
"""
