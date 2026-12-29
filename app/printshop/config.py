"""Settings. Most come from the environment, which compose.yaml sets."""

import os
from pathlib import Path

APP = Path(__file__).resolve().parent.parent
STATIC = APP / "static"
BUILT_PAGE = APP / "dist"  # what `npm run build` in web/ writes

DATA = Path(os.environ.get("DATA_DIR", "/data"))
PORT = int(os.environ.get("PORT", "8080"))
PRINTS = os.environ.get("PRINTS_DIR") if os.environ.get("PRINTS_ON") == "1" else None

# The address that needs a passkey. Without one, printshop only answers on the home network.
PUBLIC_HOST = os.environ.get("PUBLIC_HOST", "").lower()
# The old home address, which now only sends visitors to PUBLIC_HOST
MOVED_HOST = "printshop.local"
HOSTS = set(os.environ.get("HOSTS", "printshop.local,printshop.orb.local,localhost,127.0.0.1").split(","))
if PUBLIC_HOST:
    HOSTS.add(PUBLIC_HOST)
# Without a public address, https://printshop.local works on devices that trust the certificate from https.sh
LOCAL_HTTPS = os.environ.get("LOCAL_HTTPS") == "1" and not PUBLIC_HOST
LOCAL_CERTIFICATE = DATA / "printshop-local.crt"
# Where the sign-in page sends strangers who wanted the demo. Without one, it doesn't mention a demo.
DEMO_URL = os.environ.get("DEMO_URL", "")

BAMBU_API = os.environ.get("BAMBU_API", "https://api.bambulab.com")
# Where releases of printshop are listed, and the folder it's installed in, for the commands that update it
RELEASES_API = os.environ.get("RELEASES_API", "https://api.github.com")
INSTALL_DIR = os.environ.get("INSTALL_DIR", "")
# Whether update.sh, on the computer itself, installs what's asked for in this folder. Set by setup.sh.
UPDATES_ON = os.environ.get("UPDATES") == "1"
UPDATES = Path(os.environ.get("UPDATES_DIR", "/updates"))
MQTT_PORT = int(os.environ.get("BAMBU_MQTT_PORT", "8883"))
