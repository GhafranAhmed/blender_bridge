import os
import json
import subprocess
from functools import partial
from http.server import HTTPServer, SimpleHTTPRequestHandler

ROOT_DIR = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
UI_DIR = os.path.join(ROOT_DIR, "ui")
CARGO_BIN = os.path.join(ROOT_DIR, "target", "release", "neuroforge3d.exe")


class StudioHandler(SimpleHTTPRequestHandler):
    def translate_path(self, path):
        clean = path.split("?")[0]
        if clean in ("", "/", "/index.html"):
            return os.path.join(UI_DIR, "index.html")
        rel = clean.lstrip("/").replace("/", os.sep)
        return os.path.join(ROOT_DIR, rel)

    def _send_json(self, code, payload):
        body = json.dumps(payload).encode("utf-8")
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        clean = self.path.split("?")[0]
        if clean == "/favicon.ico":
            self.send_response(204)
            self.end_headers()
            return

        if clean == "/api/assets":
            gen_dir = os.path.join(ROOT_DIR, "generated")
            os.makedirs(gen_dir, exist_ok=True)
            items = []
            for fn in sorted(os.listdir(gen_dir)):
                if fn.endswith(".glb") and not any(
                    fn.endswith(s) for s in ("_LOD1.glb", "_LOD2.glb", "_colliders.glb")
                ):
                    stem = fn[:-4]
                    items.append({
                        "name": stem,
                        "glb_url": f"/generated/{fn}",
                        "has_fbx": os.path.exists(os.path.join(gen_dir, f"{stem}.fbx")),
                        "has_manifest": os.path.exists(os.path.join(gen_dir, f"{stem}_manifest.json")),
                    })
            self._send_json(200, {"assets": items})
            return

        super().do_GET()

    def do_POST(self):
        length = int(self.headers.get("Content-Length", 0))
        data = json.loads(self.rfile.read(length).decode("utf-8") or "{}")

        if self.path == "/api/generate":
            mode = data.get("mode", "world")
            prompt = data.get("prompt", "").strip()
            name = "".join(c if c.isalnum() or c == "_" else "_" for c in data.get("name", "studio_asset")).strip("_") or "studio_asset"

            cmd = [CARGO_BIN, mode, prompt, name] if os.path.exists(CARGO_BIN) else ["cargo", "run", "--release", "--", mode, prompt, name]
            proc = subprocess.run(cmd, cwd=ROOT_DIR, capture_output=True, text=True)
            out_log = (proc.stdout + "\n" + proc.stderr).strip()
            glb_exists = os.path.exists(os.path.join(ROOT_DIR, "generated", f"{name}.glb"))

            self._send_json(200 if glb_exists else 500, {
                "ok": glb_exists,
                "name": name,
                "glb_url": f"/generated/{name}.glb",
                "log": out_log,
            })
            return

        if self.path == "/api/approve-fbx":
            name = data.get("name", "")
            cmd = [CARGO_BIN, "export-fbx", name] if os.path.exists(CARGO_BIN) else ["cargo", "run", "--release", "--", "export-fbx", name]
            proc = subprocess.run(cmd, cwd=ROOT_DIR, capture_output=True, text=True)
            out_log = (proc.stdout + "\n" + proc.stderr).strip()
            fbx_exists = os.path.exists(os.path.join(ROOT_DIR, "generated", f"{name}.fbx"))

            self._send_json(200 if fbx_exists else 500, {
                "ok": fbx_exists,
                "fbx_url": f"/generated/{name}.fbx",
                "log": out_log,
            })
            return

        self._send_json(404, {"error": "Not found"})


if __name__ == "__main__":
    os.makedirs(UI_DIR, exist_ok=True)
    os.chdir(ROOT_DIR)
    handler = partial(StudioHandler, directory=ROOT_DIR)
    server = HTTPServer(("127.0.0.1", 8765), handler)
    print("NeuroForge3D Studio UI running at http://127.0.0.1:8765")
    server.serve_forever()