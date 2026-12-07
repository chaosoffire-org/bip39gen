import { extname } from "node:path";

const root = new URL("../dist/", import.meta.url);
const port = Number(Bun.env.PORT ?? 4321);
const base = normalizeBase(Bun.env.BASE_PATH ?? "/");

const contentTypes: Record<string, string> = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".wasm": "application/wasm",
  ".json": "application/json; charset=utf-8",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".ico": "image/x-icon",
  ".map": "application/json; charset=utf-8",
};

Bun.serve({
  hostname: "127.0.0.1",
  port,
  async fetch(request) {
    const url = new URL(request.url);
    let pathname = decodeURIComponent(url.pathname);
    if (base !== "/") {
      if (!pathname.startsWith(base)) {
        return new Response("not found", { status: 404 });
      }
      pathname = `/${pathname.slice(base.length)}`;
    }
    if (pathname.endsWith("/")) pathname += "index.html";

    const fileUrl = new URL(pathname.replace(/^\/+/, ""), root);
    if (!fileUrl.href.startsWith(root.href)) {
      return new Response("forbidden", { status: 403 });
    }

    const file = Bun.file(fileUrl);
    if (!(await file.exists())) {
      return new Response("not found", { status: 404 });
    }

    return new Response(file, {
      headers: {
        "content-type":
          contentTypes[extname(fileUrl.pathname)] ?? "application/octet-stream",
        "cache-control": "no-store",
      },
    });
  },
});

console.log(`serving dist on http://127.0.0.1:${port}${base}`);

function normalizeBase(value: string): string {
  const withLeading = value.startsWith("/") ? value : `/${value}`;
  return withLeading.endsWith("/") ? withLeading : `${withLeading}/`;
}
