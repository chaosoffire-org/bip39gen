import { expect, test, type Page } from "@playwright/test";

const ZERO_12 =
  "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const PASSPHRASE_12 =
  "rug alcohol idle about rain great cart dutch shove give person cattle";
const HYBRID_12 =
  "measure unique club happy inhale future virus advice garment tackle wolf disorder";

async function mnemonicWords(page: Page): Promise<string[]> {
  return page
    .locator("#mnemonic .word")
    .evaluateAll((elements) => elements.map((element) => element.textContent ?? ""));
}

async function expectMnemonic(page: Page, expected: string, timeout = 10_000) {
  await expect
    .poll(async () => (await mnemonicWords(page)).join(" "), { timeout })
    .toBe(expected);
}

async function openAdvanced(page: Page) {
  await page.getByTestId("advanced-toggle").check();
  await expect(page.getByTestId("advanced-warning")).toBeVisible();
}

async function moveMouse(page: Page, count = 12) {
  await page.getByTestId("entropy-pad").scrollIntoViewIfNeeded();
  const box = await page.getByTestId("entropy-pad").boundingBox();
  if (!box) return;
  for (let index = 0; index < count; index++) {
    await page.mouse.move(
      box.x + 12 + ((index * 41) % Math.max(1, box.width - 24)),
      box.y + 12 + ((index * 29) % Math.max(1, box.height - 24)),
    );
    await page.waitForTimeout(70);
  }
}

async function generateDeterministicHexZero(page: Page) {
  await openAdvanced(page);
  await page.getByTestId("mode-det").click();
  await page.getByTestId("det-hex").check();
  await page
    .getByTestId("det-hex-input")
    .fill("00000000000000000000000000000000");
  await page.getByTestId("generate").click();
  await expectMnemonic(page, ZERO_12);
}

test.beforeEach(async ({ page }) => {
  await page.goto("./");
  await expect(page.getByTestId("wasm-status")).toContainText("ready", {
    timeout: 20_000,
  });
});

test("basic 12 and 24 words", async ({ page }) => {
  await page.getByTestId("generate").click();
  await expect.poll(async () => (await mnemonicWords(page)).length).toBe(12);

  await page.locator('[data-role="words"] [data-words="24"]').click();
  await page.getByTestId("generate").click();
  await expect.poll(async () => (await mnemonicWords(page)).length).toBe(24);
});

test("advanced RNG with mouse and optional sources", async ({ page }) => {
  await openAdvanced(page);
  await expect(page.getByTestId("mode-rng")).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(page.getByTestId("use-mouse")).toBeChecked();

  await moveMouse(page);
  await expect
    .poll(
      async () =>
        (await page.getByTestId("entropy-status").innerText()) !== "0 samples",
    )
    .toBe(true);

  await page.getByTestId("use-hex").check();
  await page.getByTestId("rng-hex").fill("6162");
  await page.getByTestId("use-base64").check();
  await page.getByTestId("rng-base64").fill("Yw==");
  await page.getByTestId("use-passphrase").check();
  await page.getByTestId("rng-passphrase").fill("de");

  await page.getByTestId("generate").click();
  await expect.poll(async () => (await mnemonicWords(page)).length).toBe(12);
});

test("deterministic modes and vectors", async ({ page }) => {
  await openAdvanced(page);
  await page.getByTestId("mode-det").click();
  await expect(page.getByTestId("det-warning")).toContainText("reproduce");

  await page.getByTestId("det-base64-input").fill("AAAAAAAAAAAAAAAAAAAAAA==");
  await page.getByTestId("generate").click();
  await expectMnemonic(page, ZERO_12);

  await page.getByTestId("det-hex").check();
  await page
    .getByTestId("det-hex-input")
    .fill("00000000000000000000000000000000");
  await page.getByTestId("generate").click();
  await expectMnemonic(page, ZERO_12);

  await page.getByTestId("det-passphrase").check();
  await page.getByTestId("det-passphrase-input").fill("test");
  await page.getByTestId("generate").click();
  await expectMnemonic(page, PASSPHRASE_12, 60_000);

  await page.getByTestId("det-hybrid").check();
  await page.getByTestId("det-hybrid-base64").fill("Yw==");
  await page.getByTestId("det-hybrid-hex").fill("6162");
  await page.getByTestId("det-hybrid-passphrase").fill("de");
  await page.getByTestId("generate").click();
  await expectMnemonic(page, HYBRID_12, 60_000);
});

test("deterministic raw input must match selected word count", async ({
  page,
}) => {
  await openAdvanced(page);
  await page.getByTestId("mode-det").click();
  await page.getByTestId("det-base64-input").fill("AAAAAAAAAAAAAAAAAAAAAA==");
  await page.locator('[data-role="words"] [data-words="24"]').click();
  await page.getByTestId("generate").click();
  await expect(page.getByTestId("error")).toContainText("12 words");
});

test("advanced invalid hex shows an error", async ({ page }) => {
  await openAdvanced(page);
  await page.getByTestId("mode-det").click();
  await page.getByTestId("det-hex").check();
  await page.getByTestId("det-hex-input").fill("zz");
  await page.getByTestId("generate").click();
  await expect(page.getByTestId("error")).toBeVisible();
  await expect(page.getByTestId("error")).toContainText("invalid hex");
});

test("copy button copies only the words", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await generateDeterministicHexZero(page);
  await page.getByTestId("copy").click();
  const clipboard = await page.evaluate(() => navigator.clipboard.readText());
  expect(clipboard.trim()).toBe(ZERO_12);
  expect(clipboard).not.toMatch(/\b\d+\./);
});

test("manual selection copies only the words", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await generateDeterministicHexZero(page);
  await page.locator("#mnemonic").selectText();
  await page.keyboard.press("Control+C");
  const clipboard = await page.evaluate(() => navigator.clipboard.readText());
  const normalized = clipboard.trim().replace(/\s+/g, " ");
  expect(normalized).toBe(ZERO_12);
  expect(clipboard).not.toMatch(/\b\d+\./);
});

test("capture screenshots", async ({ page }) => {
  await page.getByTestId("generate").click();
  await expect.poll(async () => (await mnemonicWords(page)).length).toBe(12);
  await page.waitForTimeout(200);
  await page.screenshot({ path: "screenshots/desktop.png", fullPage: true });

  await page.locator('[data-role="words"] [data-words="24"]').click();
  await page.getByTestId("generate").click();
  await expect.poll(async () => (await mnemonicWords(page)).length).toBe(24);
  await page.waitForTimeout(200);
  await page.screenshot({ path: "screenshots/desktop-24.png", fullPage: true });

  await page.getByTestId("advanced-toggle").check();
  await page.waitForTimeout(200);
  await page.screenshot({ path: "screenshots/advanced.png", fullPage: true });

  await page.getByTestId("advanced-toggle").uncheck();
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(200);
  await page.screenshot({ path: "screenshots/mobile.png", fullPage: true });
});
