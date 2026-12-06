import { expect, test } from "@playwright/test";

const ZERO_12 =
  "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const PASSPHRASE_12 =
  "rug alcohol idle about rain great cart dutch shove give person cattle";

const wordCount = (text) => text.trim().split(/\s+/).length;

async function moveMouse(page, count = 40) {
  const box = await page.getByTestId("entropy-pad").boundingBox();
  if (!box) return;
  for (let index = 0; index < count; index++) {
    const x = box.x + 20 + ((index * 37) % Math.max(1, box.width - 40));
    const y = box.y + 20 + ((index * 23) % Math.max(1, box.height - 40));
    await page.mouse.move(x, y);
  }
}

test.beforeEach(async ({ page }) => {
  await page.goto("/");
  await expect(page.getByTestId("wasm-status")).toContainText("wasm ready", {
    timeout: 20_000,
  });
});

test("random 12/24 words with mouse entropy", async ({ page }) => {
  await page.getByTestId("tab-random").click();
  await moveMouse(page);

  await expect
    .poll(async () =>
      (await page.getByTestId("entropy-status").innerText()).startsWith("0 /"),
    )
    .toBe(false);

  await page.getByTestId("generate-random").click();
  await expect
    .poll(async () => wordCount(await page.getByTestId("mnemonic").innerText()))
    .toBe(12);

  await page.locator('[data-panel="random"] [data-words="24"]').click();
  await page.getByTestId("generate-random").click();
  await expect
    .poll(async () => wordCount(await page.getByTestId("mnemonic").innerText()))
    .toBe(24);
});

test("hybrid is random plus passphrase and returns technical details", async ({
  page,
}) => {
  await page.getByTestId("tab-hybrid").click();
  await moveMouse(page, 20);
  await page.getByTestId("input-hybrid-passphrase").fill("secret");
  await page.getByTestId("generate-hybrid").click();

  await expect
    .poll(async () => wordCount(await page.getByTestId("mnemonic").innerText()))
    .toBe(12);

  expect(
    (await page.getByTestId("meta-input").textContent()).length,
  ).toBeGreaterThan(0);
  expect(
    (await page.getByTestId("meta-salt").textContent()).length,
  ).toBeGreaterThan(0);

  const first = await page.getByTestId("mnemonic").innerText();
  await page.getByTestId("generate-hybrid").click();
  await expect
    .poll(
      async () => (await page.getByTestId("mnemonic").innerText()) !== first,
    )
    .toBe(true);
});

test("hybrid requires a passphrase", async ({ page }) => {
  await page.getByTestId("tab-hybrid").click();
  await page.getByTestId("generate-hybrid").click();
  await expect(page.getByTestId("error")).toContainText("needs a passphrase");
});

test("advanced warning gates generation until acknowledged", async ({
  page,
}) => {
  await page.getByTestId("tab-advanced").click();
  await expect(page.getByTestId("advanced-warning")).toBeVisible();
  await expect(page.getByTestId("generate-hex")).toBeDisabled();

  await page.getByTestId("advanced-ack").check();
  await expect(page.getByTestId("generate-hex")).toBeEnabled();

  await page.getByTestId("input-hex").fill("00000000000000000000000000000000");
  await page.getByTestId("generate-hex").click();
  await expect(page.getByTestId("mnemonic")).toHaveText(ZERO_12);
});

test("advanced base64 and passphrase vectors", async ({ page }) => {
  await page.getByTestId("tab-advanced").click();
  await page.getByTestId("advanced-ack").check();

  await page.getByTestId("advanced-base64").click();
  await page.getByTestId("input-base64").fill("AAAAAAAAAAAAAAAAAAAAAA==");
  await page.getByTestId("generate-base64").click();
  await expect(page.getByTestId("mnemonic")).toHaveText(ZERO_12);

  await page.getByTestId("advanced-passphrase").click();
  await page.getByTestId("input-advanced-passphrase").fill("test");
  await page.getByTestId("generate-passphrase").click();
  await expect(page.getByTestId("mnemonic")).toHaveText(PASSPHRASE_12, {
    timeout: 60_000,
  });
  await expect(page.getByTestId("meta-input")).toHaveText("74657374");
});

test("advanced invalid hex shows an error", async ({ page }) => {
  await page.getByTestId("tab-advanced").click();
  await page.getByTestId("advanced-ack").check();
  await page.getByTestId("input-hex").fill("zz");
  await page.getByTestId("generate-hex").click();
  await expect(page.getByTestId("error")).toBeVisible();
  await expect(page.getByTestId("error")).toContainText("invalid hex");
});

test("copy button copies the mnemonic", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.getByTestId("tab-random").click();
  await page.getByTestId("generate-random").click();
  await expect
    .poll(async () => wordCount(await page.getByTestId("mnemonic").innerText()))
    .toBe(12);
  await page.getByTestId("copy").click();
  const clipboard = await page.evaluate(() => navigator.clipboard.readText());
  expect(wordCount(clipboard)).toBe(12);
});

test("capture desktop and mobile screenshots", async ({ page }) => {
  await page.getByTestId("tab-random").click();
  await moveMouse(page, 48);
  await page.getByTestId("generate-random").click();
  await expect
    .poll(async () => wordCount(await page.getByTestId("mnemonic").innerText()))
    .toBe(12);
  await page.screenshot({ path: "screenshots/desktop.png", fullPage: true });
  await page.setViewportSize({ width: 390, height: 844 });
  await page.screenshot({ path: "screenshots/mobile.png", fullPage: true });
});
