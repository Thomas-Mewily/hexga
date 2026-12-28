// Lets a console example block (`stdin`, `sleep`, pause), see `console-worker.js`.
//
// The worker of the example sends a synchronous request to `__hexga-console/<run>/<call>`, which doesn't exist on the server:
// it is answered here, once the page of the example (`console.js`) says so on a `BroadcastChannel`. Nothing is kept here: the
// browser stops a service worker when it wants. Every other request of the website goes on as if this file didn't exist.
addEventListener("install", () => skipWaiting());
addEventListener("activate", (event) => event.waitUntil(clients.claim()));
addEventListener("message", (event) => { if (event.data === "claim") event.waitUntil(clients.claim()); });

// Shorter than what browsers allow for a request: the worker asks again.
const LONGEST_WAIT = 10_000;

addEventListener("fetch", (event) => {
  const url = new URL(event.request.url);
  const match = /\/__hexga-console\/([^/]+)\/(\d+)$/.exec(url.pathname);
  if (!match) return;
  const [, run, call] = match;
  event.respondWith(new Promise((resolve) => {
    const channel = new BroadcastChannel("hexga-console-" + run);
    const reply = (answer) => {
      clearTimeout(timeout);
      channel.close();
      resolve(new Response(JSON.stringify(answer), { headers: { "Content-Type": "application/json", "Cache-Control": "no-store" } }));
    };
    const timeout = setTimeout(() => reply({ again: true }), LONGEST_WAIT);
    channel.onmessage = ({ data }) => { if (data.answer && data.call === +call) reply(data.answer); };
    channel.postMessage({ ask: url.searchParams.get("ask"), ms: +url.searchParams.get("ms"), outputs: +url.searchParams.get("outputs"), call: +call });
  }));
});
