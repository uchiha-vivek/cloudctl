#!/usr/bin/env python3
"""Tiny, dependency-free mock ARM server for Hurl tests.

Serves canned ARM-shaped JSON responses so Hurl scripts under
`tests/hurl/` can exercise the same HTTP contract `cloudctl-provider-azure`
speaks, without ever touching real Azure. Not used by any Rust test
(those use `wiremock` directly, see `crates/provider-azure/src/lib.rs`)
-- this exists purely so `tests/hurl/*.hurl` files have a real HTTP
server to talk to in CI.

Usage: python3 mock_server.py <port>
"""

import json
import sys
from http.server import BaseHTTPRequestHandler, HTTPServer

ROUTES = {
    "/happy/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Compute/virtualMachines": (
        200,
        {
            "value": [
                {
                    "id": "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Compute/virtualMachines/web-1",
                    "name": "web-1",
                    "location": "eastus",
                    "tags": {"env": "prod"},
                    "properties": {
                        "hardwareProfile": {"vmSize": "Standard_D4s_v5"},
                        "storageProfile": {"osDisk": {"osType": "Linux"}},
                        "networkProfile": {"networkInterfaces": []},
                    },
                }
            ]
        },
    ),
    "/unauthorized/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Compute/virtualMachines": (
        401,
        {"error": {"code": "AuthenticationFailed", "message": "token invalid"}},
    ),
    "/notfound/subscriptions/sub-1/resourceGroups/rg-missing/providers/Microsoft.Compute/virtualMachines": (
        404,
        {"error": {"code": "ResourceGroupNotFound", "message": "resource group 'rg-missing' not found"}},
    ),
}


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):  # noqa: N802 (http.server API)
        path = self.path.split("?", 1)[0]
        status, body = ROUTES.get(path, (404, {"error": {"code": "NotFound", "message": "no mock route"}}))
        payload = json.dumps(body).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def log_message(self, fmt, *args):  # keep CI logs quiet
        pass


if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 4010
    HTTPServer(("127.0.0.1", port), Handler).serve_forever()
