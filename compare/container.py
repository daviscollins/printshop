"""
Starts these programs again inside a container that has both servers. It has no network but its own, so nothing here can
reach a real printer, Bambu or GitHub.

"Today's server" is the Python one that printshop had up to 1.6.6. It's only in the history, and on the branch `python`,
so it's unpacked from there.
"""

import io
import os
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PYTHON = ROOT / "compare/python.tmp"  # Git ignores it
PYTHON_COMMIT = "7cfed110c314fd67b6e9b5d6445bf0b08ab0833c"  # the last one with the Python server
ANSWERS = ROOT / "web/src/types.check.ts"  # see types_check.py


def is_inside():
    return "COMPARING" in os.environ


def go_inside(server=True):
    """Returns only inside the container. `server` says whether the new server is needed, which has to be compiled."""
    if is_inside():
        return
    unpack_python()
    # Names of their own, so that an installation on this computer keeps its images
    build("printshop-compare:today", PYTHON / "docker")
    if server:
        build("printshop-compare:new", "server")
        build("printshop-compare:both", "-", input=BOTH)
    image = f"printshop-compare:{'both' if server else 'today'}"
    command = ["docker", "run", "--rm", "--init", "--network", "none", "--cap-drop", "ALL", "--cap-add", "NET_ADMIN"]
    command += ["--tmpfs", "/tmp:exec", "-v", f"{ROOT}:/src", "-w", "/src", "-e", "COMPARING=1", "-e", "TZ=America/New_York"]
    command += ["-e", "PYTHONDONTWRITEBYTECODE=1"]
    # On Linux the container can only write what everyone may
    ANSWERS.touch()
    ANSWERS.chmod(0o666)
    sys.exit(subprocess.run([*command, image, "python", *sys.argv]).returncode)


def unpack_python():
    if (PYTHON / PYTHON_COMMIT).exists():
        return
    asked = ["git", "archive", PYTHON_COMMIT, "app", "tests", "docker"]
    packed = subprocess.run(asked, cwd=ROOT, capture_output=True)
    if packed.returncode:
        sys.exit("The Python server isn't in this copy's history. Get it with: git fetch --unshallow")
    shutil.rmtree(PYTHON, ignore_errors=True)
    with tarfile.open(fileobj=io.BytesIO(packed.stdout)) as files:
        files.extractall(PYTHON, filter="data")
    (PYTHON / PYTHON_COMMIT).touch()


def build(name, folder, **how):
    subprocess.run(["docker", "build", "-q", "-t", name, folder], cwd=ROOT, check=True, stdout=subprocess.DEVNULL, **how)


BOTH = b"""FROM printshop-compare:new AS new
FROM printshop-compare:today
COPY --from=new /usr/local/bin/printshop /usr/local/bin/printshop
"""
