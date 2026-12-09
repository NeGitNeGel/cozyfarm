"""Serve the web build locally: web/index.html, the JS bundle and the release wasm on one port.

Usage: cargo build --release --target wasm32-unknown-unknown && python3 tools/serve_web.py [port]
Then open http://localhost:8765/ (try ?seed=42&day=10&phase=50 to jump to a moment).
"""
import functools
import http.server
import shutil
import sys
import tempfile
from pathlib import Path

root = Path(__file__).resolve().parent.parent
site = Path(tempfile.mkdtemp(prefix="cozy_site_"))
for f in ["web/index.html", "web/mq_js_bundle.js", "target/wasm32-unknown-unknown/release/cozyfarm.wasm"]:
    shutil.copy(root / f, site)
port = int(sys.argv[1]) if len(sys.argv) > 1 else 8765
handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(site))
http.server.SimpleHTTPRequestHandler.extensions_map[".wasm"] = "application/wasm"
print(f"Serving {site} on http://localhost:{port}/")
http.server.ThreadingHTTPServer(("", port), handler).serve_forever()
