"""
Starts the program again inside a container that has the server. It has no network but its own, so nothing here can reach
a real printer, Bambu or GitHub.
"""

import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def is_inside():
    return "COMPARING" in os.environ


def go_inside():
    """Returns only inside the container."""
    if is_inside():
        return
    # Names of their own, so that an installation on this computer keeps its images
    build("printshop-compare:tools", "-", input=(ROOT / "compare/Dockerfile").read_bytes())
    build("printshop-compare:new", "server")
    build("printshop-compare:both", "-", input=BOTH)
    command = ["docker", "run", "--rm", "--init", "--network", "none", "--cap-drop", "ALL", "--cap-add", "NET_ADMIN"]
    command += ["--tmpfs", "/tmp:exec", "-v", f"{ROOT}:/src:ro", "-w", "/src", "-e", "COMPARING=1", "-e", "TZ=America/New_York"]
    command += ["-e", "PYTHONDONTWRITEBYTECODE=1"]
    sys.exit(subprocess.run([*command, "printshop-compare:both", "python", *sys.argv]).returncode)


def build(name, folder, **how):
    subprocess.run(["docker", "build", "-q", "-t", name, folder], cwd=ROOT, check=True, stdout=subprocess.DEVNULL, **how)


BOTH = b"""FROM printshop-compare:new AS new
FROM printshop-compare:tools
COPY --from=new /usr/local/bin/printshop /usr/local/bin/printshop
"""
