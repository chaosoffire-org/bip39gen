const byId = (id) => document.getElementById(id);

const statusEl = byId("wasm-status");
const advancedToggle = byId("advanced-toggle");
const advancedPanel = byId("advanced-panel");
const advancedWarning = byId("advanced-warning");
const generateBtn = byId("generate");
const output = byId("output");
const mnemonicEl = byId("mnemonic");
const addressesEl = byId("addresses");
const addrBitcoin = byId("addr-bitcoin");
const addrEthereum = byId("addr-ethereum");
const addrSolana = byId("addr-solana");
const addrTron = byId("addr-tron");
const copyBtn = byId("copy");
const errorEl = byId("error");

let wasm = null;
let currentMnemonic = "";

function setStatus(state, text) {
  statusEl.dataset.state = state;
  statusEl.textContent = text;
}

function setBusy(busy) {
  generateBtn.disabled = busy || !wasm;
  generateBtn.textContent = busy ? "Generating…" : "Generate";
}

function clearError() {
  errorEl.hidden = true;
  errorEl.textContent = "";
}

function showError(error) {
  errorEl.textContent = error?.message || String(error);
  errorEl.hidden = false;
  output.hidden = true;
  addressesEl.hidden = true;
  copyBtn.disabled = true;
  currentMnemonic = "";
}

function showResult(result) {
  clearError();
  currentMnemonic = result?.mnemonic || "";
  const words = currentMnemonic.trim() ? currentMnemonic.trim().split(/\s+/) : [];
  mnemonicEl.dataset.count = String(words.length);
  mnemonicEl.replaceChildren(
    ...words.map((word, index) => {
      const span = document.createElement("span");
      span.className = "word";
      span.dataset.index = String(index + 1);
      span.textContent = word;
      return span;
    }),
  );
  output.hidden = false;
  copyBtn.disabled = !currentMnemonic;

  try {
    const addresses = wasm.derive_addresses(currentMnemonic);
    addrBitcoin.textContent = addresses.bitcoin;
    addrEthereum.textContent = addresses.ethereum;
    addrSolana.textContent = addresses.solana;
    addrTron.textContent = addresses.tron;
    addressesEl.hidden = false;
  } catch (error) {
    addressesEl.hidden = true;
    console.error(error);
  }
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

function words() {
  const active = document.querySelector(
    '[data-role="words"] button[aria-pressed="true"]',
  );
  return Number(active?.dataset.words || 12);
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

const modeButtons = Array.from(document.querySelectorAll("[data-mode]"));
const modePanels = Array.from(document.querySelectorAll("[data-mode-panel]"));

function selectMode(mode) {
  for (const button of modeButtons) {
    button.setAttribute("aria-pressed", String(button.dataset.mode === mode));
  }
  for (const panel of modePanels) {
    panel.hidden = panel.dataset.modePanel !== mode;
  }
}

for (const button of modeButtons) {
  button.addEventListener("click", () => selectMode(button.dataset.mode));
}

advancedToggle.addEventListener("change", () => {
  advancedPanel.hidden = !advancedToggle.checked;
  advancedWarning.hidden = !advancedToggle.checked;
  if (advancedToggle.checked) requestAnimationFrame(resizeCanvas);
});

const useMouse = byId("use-mouse");
const mousePad = byId("mouse-pad-wrap");
useMouse.addEventListener("change", () => {
  mousePad.hidden = !useMouse.checked;
  if (useMouse.checked) requestAnimationFrame(resizeCanvas);
});

function bindOptional(checkboxId, inputId) {
  const checkbox = byId(checkboxId);
  const input = byId(inputId);
  checkbox.addEventListener("change", () => {
    input.hidden = !checkbox.checked;
  });
}

bindOptional("use-hex", "rng-hex");
bindOptional("use-base64", "rng-base64");
bindOptional("use-passphrase", "rng-passphrase");

const detRadios = Array.from(document.querySelectorAll('input[name="det"]'));
const detPanels = {
  base64: byId("det-base64-input"),
  hex: byId("det-hex-input"),
  passphrase: byId("det-passphrase-input"),
  hybrid: byId("det-hybrid-fields"),
};

function selectDeterministic(value) {
  for (const [key, panel] of Object.entries(detPanels)) {
    panel.hidden = key !== value;
  }
}

for (const radio of detRadios) {
  radio.addEventListener("change", () => {
    if (radio.checked) selectDeterministic(radio.value);
  });
}

const canvas = byId("entropy-pad");
const ctx = canvas.getContext("2d");
const entropyStatus = byId("entropy-status");

const MAX_SAMPLES = 256;
const samples = [];
let nextSampleAt = 0;
let lastSampleAt = 0;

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
  ctx.strokeStyle = "rgba(31, 29, 26, 0.07)";
  ctx.lineWidth = 1;
  for (let x = 0; x <= width; x += 24) {
    ctx.beginPath();
    ctx.moveTo(x, 0);
    ctx.lineTo(x, height);
    ctx.stroke();
  }
  for (let y = 0; y <= height; y += 24) {
    ctx.beginPath();
    ctx.moveTo(0, y);
    ctx.lineTo(width, y);
    ctx.stroke();
  }
}

function drawTrail() {
  if (samples.length < 2) return;
  ctx.lineWidth = 1.5;
  ctx.strokeStyle = "rgba(31, 90, 69, 0.65)";
  ctx.beginPath();
  ctx.moveTo(samples[0].x, samples[0].y);
  for (let index = 1; index < samples.length; index++) {
    ctx.lineTo(samples[index].x, samples[index].y);
  }
  ctx.stroke();
  const last = samples[samples.length - 1];
  ctx.fillStyle = "rgba(31, 90, 69, 0.8)";
  ctx.beginPath();
  ctx.arc(last.x, last.y, 2.3, 0, Math.PI * 2);
  ctx.fill();
}

function updateEntropyStatus() {
  entropyStatus.textContent = `${samples.length} samples`;
}

function samplePointer(event) {
  const now = performance.now();
  if (now < nextSampleAt) return;
  nextSampleAt = now + 40 + Math.random() * 60;
  const rect = canvas.getBoundingClientRect();
  samples.push({
    x: event.clientX - rect.left,
    y: event.clientY - rect.top,
    dt: lastSampleAt ? now - lastSampleAt : 0,
    dx: event.movementX || 0,
    dy: event.movementY || 0,
    p: event.pressure || 0,
  });
  lastSampleAt = now;
  if (samples.length > MAX_SAMPLES) samples.shift();
  drawTrail();
  updateEntropyStatus();
}

canvas.addEventListener("pointermove", (event) => {
  event.preventDefault();
  samplePointer(event);
});

byId("entropy-reset").addEventListener("click", () => {
  samples.length = 0;
  lastSampleAt = 0;
  nextSampleAt = 0;
  drawGrid();
  updateEntropyStatus();
});

window.addEventListener("resize", () => requestAnimationFrame(resizeCanvas));

async function userSeed() {
  if (!useMouse.checked || samples.length === 0) return new Uint8Array(0);
  if (!globalThis.crypto?.subtle) {
    throw new Error(
      "Web Crypto is unavailable; serve this page over https:// or http://localhost.",
    );
  }

  const buffer = new ArrayBuffer(samples.length * 24);
  const view = new DataView(buffer);
  samples.forEach((sample, index) => {
    const offset = index * 24;
    view.setFloat32(offset, sample.x, true);
    view.setFloat32(offset + 4, sample.y, true);
    view.setFloat32(offset + 8, sample.dt, true);
    view.setFloat32(offset + 12, sample.dx, true);
    view.setFloat32(offset + 16, sample.dy, true);
    view.setFloat32(offset + 20, sample.p, true);
  });
  const digest = await crypto.subtle.digest("SHA-256", buffer);
  return new Uint8Array(digest);
}

const splitList = (value) =>
  value
    .split(/[\s,]+/)
    .map((item) => item.trim())
    .filter(Boolean);

const splitLines = (value) =>
  value
    .split(/\r?\n/)
    .map((item) => item.trim())
    .filter(Boolean);

generateBtn.addEventListener("click", async () => {
  if (!advancedToggle.checked) {
    run((module) => module.random(words()));
    return;
  }

  const mode = modeButtons.find(
    (button) => button.getAttribute("aria-pressed") === "true",
  )?.dataset.mode;

  if (mode === "rng") {
    let user = new Uint8Array(0);
    try {
      user = await userSeed();
    } catch (error) {
      showError(error);
      return;
    }
    const spec = {
      hex: byId("use-hex").checked ? splitList(byId("rng-hex").value) : [],
      base64: byId("use-base64").checked
        ? splitList(byId("rng-base64").value)
        : [],
      passphrase:
        byId("use-passphrase").checked && byId("rng-passphrase").value
          ? [byId("rng-passphrase").value]
          : [],
    };
    run((module) => module.rng_with_sources(words(), user, spec));
    return;
  }

  const selected = detRadios.find((radio) => radio.checked)?.value || "base64";
  if (selected === "base64" || selected === "hex") {
    const input =
      selected === "base64"
        ? byId("det-base64-input").value
        : byId("det-hex-input").value;
    run((module) => {
      const result =
        selected === "base64"
          ? module.from_base64(input)
          : module.from_hex(input);
      if (result.words !== words()) {
        throw new Error(
          `Input is ${result.words} words; select ${result.words} or change the input.`,
        );
      }
      return result;
    });
    return;
  }

  if (selected === "passphrase") {
    const passphrase = byId("det-passphrase-input").value;
    if (!passphrase) {
      showError(new Error("Passphrase must not be empty."));
      return;
    }
    run((module) => module.from_passphrase(passphrase, words()));
    return;
  }

  run((module) =>
    module.hybrid({
      random: false,
      hex: splitList(byId("det-hybrid-hex").value),
      base64: splitList(byId("det-hybrid-base64").value),
      passphrase: splitLines(byId("det-hybrid-passphrase").value),
      words: words(),
    }),
  );
});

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
  copyBtn.textContent = "Copied";
  setTimeout(() => {
    copyBtn.textContent = "Copy";
  }, 1200);
});

async function boot() {
  try {
    const wasmUrl = new URL("./wasm/bip39gen_wasm.js", import.meta.url).href;
    const module = await import(wasmUrl);
    await module.default();
    wasm = module;
    setStatus("ready", "ready");
    setBusy(false);
  } catch (error) {
    setStatus("error", "failed");
    showError(error);
  }
}

boot();
