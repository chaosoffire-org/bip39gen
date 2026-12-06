const byId = (id) => document.getElementById(id);

const statusEl = byId("wasm-status");
const statusText = statusEl.querySelector(".status-text");
const output = byId("output");
const mnemonicEl = byId("mnemonic");
const wordBadge = byId("word-count-badge");
const errorEl = byId("error");
const busyEl = byId("busy");
const techEl = byId("tech");
const metaInput = byId("meta-input");
const metaSalt = byId("meta-salt");
const copyBtn = byId("copy");

let wasm = null;
let currentMnemonic = "";

function setStatus(state, text) {
  statusEl.dataset.state = state;
  statusText.textContent = text;
}

function updateButtons() {
  const busy = !busyEl.hidden;
  const advancedAck = byId("advanced-ack");
  for (const button of document.querySelectorAll("[data-generate]")) {
    const advanced = button.dataset.generate.startsWith("from-");
    button.disabled = busy || !wasm || (advanced && !advancedAck.checked);
  }
}

function setBusy(busy) {
  busyEl.hidden = !busy;
  updateButtons();
}

function clearError() {
  errorEl.hidden = true;
  errorEl.textContent = "";
}

function showError(error) {
  const message = error?.message || String(error);
  busyEl.hidden = true;
  errorEl.textContent = message;
  errorEl.hidden = false;
  output.hidden = true;
  copyBtn.disabled = true;
  currentMnemonic = "";
  updateButtons();
}

function showResult(result) {
  clearError();
  busyEl.hidden = true;
  currentMnemonic = result?.mnemonic || "";
  mnemonicEl.textContent = currentMnemonic;
  const words = currentMnemonic.trim()
    ? currentMnemonic.trim().split(/\s+/).length
    : 0;
  wordBadge.textContent = `${words} words`;

  const hasTech = Boolean(result?.input_hex || result?.salt_hex);
  techEl.hidden = !hasTech;
  if (hasTech) {
    metaInput.textContent = result.input_hex || "—";
    metaSalt.textContent = result.salt_hex || "—";
  }

  output.hidden = false;
  copyBtn.disabled = !currentMnemonic;
  updateButtons();
  output.scrollIntoView({ behavior: "smooth", block: "nearest" });
}

async function run(producer) {
  if (!wasm) return;
  clearError();
  setBusy(true);
  await new Promise((resolve) => setTimeout(resolve, 30));
  try {
    showResult(producer(wasm));
  } catch (error) {
    showError(error);
  } finally {
    setBusy(false);
  }
}

const tabs = Array.from(document.querySelectorAll('[role="tab"]'));
const panels = Array.from(document.querySelectorAll("[data-panel]"));
const entropyBlock = byId("entropy-block");

function selectTab(mode) {
  for (const tab of tabs) {
    const active = tab.dataset.mode === mode;
    tab.setAttribute("aria-selected", String(active));
    tab.tabIndex = active ? 0 : -1;
  }
  for (const panel of panels) {
    panel.hidden = panel.dataset.panel !== mode;
  }
  entropyBlock.hidden = mode === "advanced";
  if (mode !== "advanced") requestAnimationFrame(resizeCanvas);
  clearError();
}

for (const tab of tabs) {
  tab.addEventListener("click", () => selectTab(tab.dataset.mode));
  tab.addEventListener("keydown", (event) => {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    event.preventDefault();
    const index = tabs.indexOf(tab);
    const step = event.key === "ArrowRight" ? 1 : tabs.length - 1;
    const next = tabs[(index + step) % tabs.length];
    selectTab(next.dataset.mode);
    next.focus();
  });
}

for (const group of document.querySelectorAll('[data-role="words"]')) {
  group.addEventListener("click", (event) => {
    const button = event.target.closest("button[data-words]");
    if (!button) return;
    for (const item of group.querySelectorAll("button")) {
      item.setAttribute("aria-pressed", String(item === button));
    }
  });
}

function wordsIn(panel) {
  const active = panel.querySelector(
    '[data-role="words"] button[aria-pressed="true"]',
  );
  return Number(active?.dataset.words || 12);
}

const advancedTabs = Array.from(document.querySelectorAll("[data-advanced]"));
const advancedPanels = Array.from(
  document.querySelectorAll("[data-advanced-panel]"),
);

function selectAdvanced(mode) {
  for (const button of advancedTabs) {
    button.setAttribute(
      "aria-pressed",
      String(button.dataset.advanced === mode),
    );
  }
  for (const panel of advancedPanels) {
    panel.hidden = panel.dataset.advancedPanel !== mode;
  }
  clearError();
}

for (const button of advancedTabs) {
  button.addEventListener("click", () =>
    selectAdvanced(button.dataset.advanced),
  );
}

byId("advanced-ack").addEventListener("change", updateButtons);

const canvas = byId("entropy-pad");
const ctx = canvas.getContext("2d");
const entropyStatus = byId("entropy-status");
const entropyFill = byId("entropy-fill");
const padHint = byId("pad-hint");

const MAX_SAMPLES = 512;
const TARGET_SAMPLES = 64;
const samples = [];

function resizeCanvas() {
  const rect = canvas.getBoundingClientRect();
  if (rect.width === 0 || rect.height === 0) return;
  const dpr = window.devicePixelRatio || 1;
  canvas.width = Math.max(1, Math.floor(rect.width * dpr));
  canvas.height = Math.max(1, Math.floor(rect.height * dpr));
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  drawGrid();
  drawTrail();
}

function drawGrid() {
  const width = canvas.clientWidth;
  const height = canvas.clientHeight;
  if (!width || !height) return;
  ctx.clearRect(0, 0, width, height);
  ctx.strokeStyle = "rgba(148, 163, 184, 0.08)";
  ctx.lineWidth = 1;
  const step = 24;
  for (let x = 0; x <= width; x += step) {
    ctx.beginPath();
    ctx.moveTo(x, 0);
    ctx.lineTo(x, height);
    ctx.stroke();
  }
  for (let y = 0; y <= height; y += step) {
    ctx.beginPath();
    ctx.moveTo(0, y);
    ctx.lineTo(width, y);
    ctx.stroke();
  }
}

function drawTrail() {
  if (samples.length < 2) return;
  ctx.lineWidth = 1.5;
  ctx.strokeStyle = "rgba(94, 234, 212, 0.65)";
  ctx.beginPath();
  ctx.moveTo(samples[0].x, samples[0].y);
  for (let i = 1; i < samples.length; i++) {
    ctx.lineTo(samples[i].x, samples[i].y);
  }
  ctx.stroke();

  const last = samples[samples.length - 1];
  ctx.fillStyle = "rgba(94, 234, 212, 0.9)";
  ctx.beginPath();
  ctx.arc(last.x, last.y, 2.5, 0, Math.PI * 2);
  ctx.fill();
}

function updateEntropyStatus() {
  const count = samples.length;
  entropyStatus.textContent = `${count} / ${TARGET_SAMPLES} samples`;
  entropyStatus.dataset.state =
    count >= TARGET_SAMPLES ? "ready" : "collecting";
  entropyFill.style.width = `${Math.min(100, (count / TARGET_SAMPLES) * 100)}%`;
  padHint.classList.toggle("is-hidden", count > 0);
}

function samplePointer(event) {
  const rect = canvas.getBoundingClientRect();
  samples.push({
    x: event.clientX - rect.left,
    y: event.clientY - rect.top,
    t: performance.now(),
    dx: event.movementX || 0,
    dy: event.movementY || 0,
  });
  if (samples.length > MAX_SAMPLES) samples.shift();
  drawTrail();
  updateEntropyStatus();
}

canvas.addEventListener("pointermove", (event) => {
  event.preventDefault();
  samplePointer(event);
});

function resetEntropy() {
  samples.length = 0;
  drawGrid();
  updateEntropyStatus();
}

byId("entropy-reset").addEventListener("click", resetEntropy);
window.addEventListener("resize", () => requestAnimationFrame(resizeCanvas));

async function userSeed() {
  if (samples.length === 0) return new Uint8Array(0);
  if (!globalThis.crypto?.subtle) {
    throw new Error(
      "Web Crypto is unavailable; serve this page over https:// or http://localhost.",
    );
  }

  const buffer = new ArrayBuffer(samples.length * 20);
  const view = new DataView(buffer);
  samples.forEach((sample, index) => {
    const offset = index * 20;
    view.setFloat32(offset, sample.x, true);
    view.setFloat32(offset + 4, sample.y, true);
    view.setFloat32(offset + 8, sample.t, true);
    view.setFloat32(offset + 12, sample.dx, true);
    view.setFloat32(offset + 16, sample.dy, true);
  });
  const digest = await crypto.subtle.digest("SHA-256", buffer);
  return new Uint8Array(digest);
}

const randomPanel = document.querySelector('[data-panel="random"]');
const hybridPanel = document.querySelector('[data-panel="hybrid"]');
const advancedPanel = document.querySelector('[data-panel="advanced"]');

byId("generate-random").addEventListener("click", async () => {
  try {
    const user = await userSeed();
    run((module) =>
      module.random_with_user_entropy(wordsIn(randomPanel), user),
    );
  } catch (error) {
    showError(error);
  }
});

byId("generate-hybrid").addEventListener("click", async () => {
  const passphrase = byId("input-hybrid-passphrase").value;
  if (!passphrase) {
    showError(new Error("Hybrid mode needs a passphrase."));
    return;
  }
  try {
    const user = await userSeed();
    run((module) =>
      module.hybrid_random_passphrase(wordsIn(hybridPanel), user, passphrase),
    );
  } catch (error) {
    showError(error);
  }
});

byId("generate-hex").addEventListener("click", () => {
  run((module) => module.from_hex(byId("input-hex").value));
});

byId("generate-base64").addEventListener("click", () => {
  run((module) => module.from_base64(byId("input-base64").value));
});

byId("generate-passphrase").addEventListener("click", () => {
  const passphrase = byId("input-advanced-passphrase").value;
  if (!passphrase) {
    showError(new Error("Passphrase must not be empty."));
    return;
  }
  run((module) => module.from_passphrase(passphrase, wordsIn(advancedPanel)));
});

function bindPassphraseToggle(buttonId, inputId) {
  const button = byId(buttonId);
  const input = byId(inputId);
  button.addEventListener("click", () => {
    const show = input.type === "password";
    input.type = show ? "text" : "password";
    button.textContent = show ? "Hide" : "Show";
  });
}

bindPassphraseToggle("toggle-hybrid-passphrase", "input-hybrid-passphrase");
bindPassphraseToggle("toggle-advanced-passphrase", "input-advanced-passphrase");

copyBtn.addEventListener("click", async () => {
  if (!currentMnemonic) return;
  try {
    await navigator.clipboard.writeText(currentMnemonic);
  } catch {
    const textarea = document.createElement("textarea");
    textarea.value = currentMnemonic;
    textarea.setAttribute("readonly", "");
    textarea.style.position = "fixed";
    textarea.style.opacity = "0";
    document.body.appendChild(textarea);
    textarea.select();
    document.execCommand("copy");
    textarea.remove();
  }
  const previous = copyBtn.textContent;
  copyBtn.textContent = "Copied";
  setTimeout(() => {
    copyBtn.textContent = previous;
  }, 1400);
});

async function boot() {
  try {
    const wasmUrl = new URL('./wasm/bip39gen_wasm.js', import.meta.url).href;
    const module = await import(wasmUrl);
    await module.default();
    wasm = module;
    setStatus("ready", "wasm ready");
    setBusy(false);
    resizeCanvas();
    updateEntropyStatus();
  } catch (error) {
    console.error(error);
    setStatus("error", "wasm failed");
    showError(
      new Error(
        `WASM failed to load. Serve this page over http:// (not file://). ${
          error?.message || error
        }`,
      ),
    );
  }
}

boot();
