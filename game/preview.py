"""Build the local browser client, then serve only its runtime assets."""
import argparse
import http.server
from pathlib import Path
import subprocess
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parent
WEB = ROOT / "web"
TARGET = "wasm32-unknown-unknown"
FILES = {
    "/": WEB / "index.html",
    "/range.wasm": ROOT / "target" / TARGET / "release" / "bellward_effects.wasm",
    **{"/" + name: WEB / name for name in
       ("app.js", "gpu.js", "webgl.js", "style.css", "ink.wgsl", "bloom.wgsl")},
}


class Preview(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        route = urlsplit(self.path).path
        data = self.server.bundle.get(route)
        if data is None:
            self.send_error(404)
            return
        mime = {
            "": "text/html; charset=utf-8",
            ".wasm": "application/wasm",
            ".js": "text/javascript",
            ".json": "application/json",
            ".css": "text/css",
        }.get(Path(route).suffix, "text/plain")
        self.send_response(200)
        self.send_header("Content-Type", mime)
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(data)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=46240)
    args = parser.parse_args()
    subprocess.run(["cargo", "build", "--locked", "--lib", "--no-default-features", "--target", TARGET,
                     "--release", "-j", "3", "--target-dir", "target"], cwd=ROOT, check=True)
    shaders = subprocess.check_output(["cargo", "run", "--locked", "--no-default-features", "--features",
                                       "webgl", "--bin", "webgl-shaders", "-j", "3"], cwd=ROOT)
    # Keep scene indices, vertex data and both shader variants from the same build.
    bundle = {route: path.read_bytes() for route, path in FILES.items()}
    bundle["/shaders.json"] = shaders
    with http.server.ThreadingHTTPServer(("127.0.0.1", args.port), Preview) as server:
        server.bundle = bundle
        print(f"Spell range: http://127.0.0.1:{server.server_port}/", flush=True)
        server.serve_forever()
