// What every egui app on the site kit must do (plan P7c). An app copies this file and edits
// the four values below; see docs/EGUI_APPS.md in spodeian-core.
import { existsSync } from "node:fs";
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type BrowserContext, type Page } from "@playwright/test";

/** Where the app is mounted. */
const APP = existsSync("../crates/xtask") ? "/app/" : "/";
/** A button on the first screen. */
const FIRST_CONTROL = /Add item/;
/**
 * A button that takes itself off the screen when used. The last match is used: egui numbers
 * widgets by position, so removing an earlier one would hand its focus to the next.
 */
const VANISHING = /^Delete$/;
/** The slowest first frame accepted here: software rendering on a busy CI runner. */
const FIRST_FRAME_MS = 15_000;

async function open(page: Page) {
  await page.goto(APP);
  await expect(page.getByRole("button", { name: FIRST_CONTROL }).first()).toBeAttached({
    timeout: 30_000,
  });
}

// One load of the app serves every test below: an app's wasm runs to megabytes, and reloading it
// for each check dominated the run. The tests run in order on one page, so the one that changes the
// screen (focus) comes last.
test.describe.serial("the app's first screen", () => {
  let context: BrowserContext;
  let page: Page;
  // A wasm panic shows up in the console.
  let errors: string[] = [];

  test.beforeAll(async ({ browser, baseURL }) => {
    test.setTimeout(90_000);
    // axe-core needs a page from `newContext()`, not `newPage()`.
    context = await browser.newContext({ baseURL });
    page = await context.newPage();
    page.on("console", (message) => {
      if (message.type() === "error") errors.push(message.text());
    });
    page.on("pageerror", (error) => errors.push(error.message));
    // egui publishes its accessibility tree with the frame it paints, so the first mirrored
    // control dates the first frame. (Counting draw calls sees nothing in headless Chromium.)
    await page.addInitScript(() => {
      new MutationObserver((_, observer) => {
        if (document.querySelector("[role=application] [role=button], [role=application] button")) {
          (window as any).firstFrame = performance.now();
          observer.disconnect();
        }
      }).observe(document, { childList: true, subtree: true, attributes: true });
    });
    await open(page);
  });
  test.afterAll(() => context.close());
  test.afterEach(() => {
    const seen = errors;
    errors = [];
    expect(seen).toEqual([]);
  });

  test("the first frame is painted in time", async ({}, info) => {
    const millis = await page.evaluate(() => (window as any).firstFrame as number);
    info.annotations.push({ type: "first frame (ms)", description: String(Math.round(millis)) });
    console.log(`first frame: ${Math.round(millis)} ms`);
    expect(millis).toBeLessThan(FIRST_FRAME_MS);
    // A blank canvas compresses to almost nothing.
    await expect.poll(async () => (await page.locator("canvas").screenshot()).length).toBeGreaterThan(8_000);
  });

  test("the accessibility tree has no unnamed or invalid controls", async () => {
    const { violations } = await new AxeBuilder({ page }).analyze();
    expect(violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.html).join(" ")}`)).toEqual([]);
  });

  test("focus moves on when the focused control disappears", async () => {
    for (const title of ["One", "Two"]) {
      await page.getByRole("textbox", { name: "New item" }).fill(title);
      // egui enables the button on the frame after it has the text.
      const add = page.getByRole("button", { name: FIRST_CONTROL });
      await expect(add).toBeEnabled();
      await add.dispatchEvent("click");
      await expect(page.getByRole("checkbox", { name: title })).toBeAttached();
    }
    const vanishing = page.getByRole("button", { name: VANISHING });
    const before = await vanishing.count();
    expect(before).toBeGreaterThan(0);
    await vanishing.last().focus();
    await page.keyboard.press("Enter");
    await expect(vanishing).toHaveCount(before - 1);
    // Without recovery, egui drops focus and the keyboard starts again from the top.
    await expect(page.locator(":focus")).toHaveRole("button");
  });
});
