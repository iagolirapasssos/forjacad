// ForjaCAD: start-up guard for the web app (Trunk's data-initializer, imported by the page's
// module script before the app's wasm is fetched).
//
// Why: the app is one very large WebAssembly module (about 200 MB, 70 MB to download). On a
// device without enough memory, or with no WebGPU/WebGL2, compiling and running it can freeze
// the whole browser tab or the browser itself, with nothing on screen to say why. This module:
//   1. checks the browser before the download (WebAssembly, WebGPU or WebGL2, memory) and, on a
//      weak device, waits for the person to choose to go on (top-level await: the page's
//      module, which imports this one, does not start the app until then);
//   2. shows the download's progress instead of a still logo;
//   3. shows a clear message when the app fails to start or stops with an internal error
//      (a WebAssembly trap leaves a frozen canvas otherwise), with a Reload button;
//   4. says so when the start takes unusually long, with what usually helps.

const pt = /^pt\b/i.test(navigator.language || "");
const T = pt
  ? {
      checking: "Preparando o ForjaCAD…",
      downloading: (a, b) => `Baixando o ForjaCAD: ${a} de ${b}`,
      compiling: "Iniciando (isso pode levar alguns segundos)…",
      noWasm: "Este navegador não executa WebAssembly. Use uma versão recente do Chrome, Edge, Firefox ou Safari.",
      noGpu: "Este navegador não oferece WebGPU nem WebGL2, que o ForjaCAD precisa para desenhar. Ative a aceleração de hardware ou use outro navegador.",
      lowMem: (gb) => `Este dispositivo informa ${gb} GB de memória. O ForjaCAD é um programa grande e pode deixar o navegador lento ou travado aqui.`,
      mobile: "Você está em um celular ou tablet. O ForjaCAD é pensado para computador e pode travar o navegador neste aparelho.",
      goOn: "Abrir mesmo assim",
      slow: "Está demorando mais que o normal. Feche outras abas pesadas e aguarde; se nada mudar, recarregue a página.",
      failed: "O ForjaCAD não conseguiu iniciar.",
      crashed: "O ForjaCAD encontrou um erro interno e parou para não travar o navegador.",
      crashHelp: "Ao recarregar, os projetos guardados neste navegador podem ser recuperados.",
      reload: "Recarregar",
      details: "Detalhes",
    }
  : {
      checking: "Getting ForjaCAD ready…",
      downloading: (a, b) => `Downloading ForjaCAD: ${a} of ${b}`,
      compiling: "Starting (this can take a few seconds)…",
      noWasm: "This browser does not run WebAssembly. Use a recent Chrome, Edge, Firefox or Safari.",
      noGpu: "This browser offers neither WebGPU nor WebGL2, which ForjaCAD needs to draw. Turn on hardware acceleration or use another browser.",
      lowMem: (gb) => `This device reports ${gb} GB of memory. ForjaCAD is a large program and may make the browser slow or unresponsive here.`,
      mobile: "You are on a phone or tablet. ForjaCAD is made for computers and may freeze the browser on this device.",
      goOn: "Open anyway",
      slow: "This is taking longer than usual. Close other heavy tabs and wait; if nothing changes, reload the page.",
      failed: "ForjaCAD could not start.",
      crashed: "ForjaCAD hit an internal error and stopped, so it would not freeze the browser.",
      crashHelp: "After a reload, designs kept in this browser can be recovered.",
      reload: "Reload",
      details: "Details",
    };

const LOADING_ID = "solidcraft_loading";
const loading = () => document.getElementById(LOADING_ID);
let started = false;
let stopped = false;

function el(tag, attrs = {}, text) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
  if (text !== undefined) e.textContent = text;
  return e;
}

/** The line (and bar) under the logo on the loading screen. */
function status(text, fraction) {
  const box = loading();
  if (!box) return;
  let line = box.querySelector(".forja-status");
  if (!line) {
    line = el("p", { class: "forja-status", "aria-live": "polite" });
    box.appendChild(line);
  }
  line.textContent = text;
  let bar = box.querySelector(".forja-bar");
  if (fraction === undefined) {
    if (bar) bar.remove();
    return;
  }
  if (!bar) {
    bar = el("div", { class: "forja-bar" });
    bar.appendChild(el("div"));
    box.appendChild(bar);
  }
  bar.firstChild.style.width = `${Math.max(0, Math.min(1, fraction)) * 100}%`;
}

/** A message over everything, with a Reload button; replaces any earlier one. */
function panel(title, body, detail) {
  stopped = true;
  document.getElementById("forja_panel")?.remove();
  const box = el("div", { id: "forja_panel", role: "alertdialog", "aria-modal": "true" });
  const card = el("div", { class: "forja-card" });
  card.appendChild(el("h2", {}, title));
  if (body) card.appendChild(el("p", {}, body));
  if (detail) {
    const d = el("details");
    d.appendChild(el("summary", {}, T.details));
    d.appendChild(el("pre", {}, String(detail).slice(0, 4000)));
    card.appendChild(d);
  }
  const reload = el("button", { type: "button" }, T.reload);
  reload.addEventListener("click", () => location.reload());
  card.appendChild(reload);
  box.appendChild(card);
  document.body.appendChild(box);
  reload.focus();
}

/** Ask before a start that may freeze the browser; resolves when the person chooses to go on. */
function confirmStart(reasons) {
  return new Promise((resolve) => {
    const box = el("div", { id: "forja_panel", role: "dialog", "aria-modal": "true" });
    const card = el("div", { class: "forja-card" });
    card.appendChild(el("h2", {}, "ForjaCAD"));
    for (const r of reasons) card.appendChild(el("p", {}, r));
    const go = el("button", { type: "button" }, T.goOn);
    go.addEventListener("click", () => {
      box.remove();
      resolve();
    });
    card.appendChild(go);
    box.appendChild(card);
    document.body.appendChild(box);
    go.focus();
  });
}

function hasWebGl2() {
  try {
    const c = document.createElement("canvas");
    const gl = c.getContext("webgl2");
    const ok = !!gl;
    gl?.getExtension("WEBGL_lose_context")?.loseContext();
    return ok;
  } catch {
    return false;
  }
}

async function preflight() {
  status(T.checking);
  if (typeof WebAssembly !== "object" || typeof WebAssembly.instantiate !== "function") {
    panel(T.failed, T.noWasm);
    // Never resolves: the app is not started in a browser that cannot run it.
    await new Promise(() => {});
  }
  let gpu = false;
  if (navigator.gpu) {
    try {
      gpu = !!(await Promise.race([navigator.gpu.requestAdapter(), new Promise((r) => setTimeout(() => r(null), 4000))]));
    } catch {
      gpu = false;
    }
  }
  if (!gpu && !hasWebGl2()) {
    panel(T.failed, T.noGpu);
    await new Promise(() => {});
  }
  const reasons = [];
  const memory = navigator.deviceMemory; // Chromium only; at most 8, rounded down.
  if (typeof memory === "number" && memory > 0 && memory < 4) reasons.push(T.lowMem(memory));
  const mobile = navigator.userAgentData?.mobile ?? /Android|iPhone|iPad|iPod|Mobile/i.test(navigator.userAgent);
  if (mobile) reasons.push(T.mobile);
  const asked = sessionStorage.getItem("forja-go-on") === "1";
  if (reasons.length && !asked) {
    await confirmStart(reasons);
    sessionStorage.setItem("forja-go-on", "1");
  }
}

// Errors from the app after it started: a WebAssembly trap (a Rust panic aborts) leaves the
// canvas frozen; say so instead. Errors before the start are the start's own (onFailure).
function isFatal(reason) {
  if (!reason) return false;
  if (typeof WebAssembly === "object" && reason instanceof WebAssembly.RuntimeError) return true;
  const text = String(reason.message || reason);
  return /unreachable|RuntimeError|panicked|Out of memory|memory access out of bounds/i.test(text);
}
addEventListener("error", (event) => {
  if (!stopped && isFatal(event.error || event.message)) panel(T.crashed, T.crashHelp, event.error?.stack || event.message);
});
addEventListener("unhandledrejection", (event) => {
  if (!stopped && isFatal(event.reason)) panel(T.crashed, T.crashHelp, event.reason?.stack || event.reason);
});

// A start that takes much longer than usual (a slow disk, little memory, a busy machine).
const slowTimer = setTimeout(() => {
  if (!stopped && loading() && !loading().classList.contains("done")) status(T.slow);
}, 90000);
// The loading screen leaves when the app is up (src/main.rs); stop the timer then.
new MutationObserver((_, observer) => {
  if (!loading() || loading().classList.contains("done")) {
    clearTimeout(slowTimer);
    observer.disconnect();
  }
}).observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ["class"] });

await preflight();

const mb = (n) => `${(n / 1048576).toFixed(0)} MB`;

export default function initializer() {
  return {
    onStart: () => {
      started = true;
      status(T.downloading(mb(0), "…"), 0);
    },
    onProgress: ({ current, total }) => {
      if (!total) return;
      if (current >= total) status(T.compiling);
      else status(T.downloading(mb(current), mb(total)), current / total);
    },
    onFailure: (reason) => {
      clearTimeout(slowTimer);
      panel(T.failed, pt ? "Atualize o navegador ou tente outro. Se o problema continuar, recarregue a página." : "Update the browser or try another. If it goes on, reload the page.", reason?.stack || reason);
    },
  };
}

export { started };
