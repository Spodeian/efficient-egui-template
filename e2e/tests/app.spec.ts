import { existsSync } from "node:fs";
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

// egui draws to a <canvas>; egui-web-accesskit mirrors its widgets into an invisible ARIA tree,
// which is what screen readers read and what these tests drive. A test that cannot find a widget
// by role and name has found an accessibility bug. The tree is transparent and lets the mouse
// through to the canvas, so controls are activated the way assistive technology does it: a DOM
// click event (`press`), not a mouse click at a position.

// With the kit's xtask the app is at /app/ with static pages around it; without, it is the site.
const hasPages = existsSync("../crates/xtask");
const APP = hasPages ? "/app/" : "/";

/** Activates a control like a screen reader does. */
async function press(page: Page, role: "button" | "checkbox", name: string | RegExp) {
  await page.getByRole(role, { name }).first().dispatchEvent("click");
}

/** Waits until egui has run its first frame and published the accessibility tree. */
async function ready(page: Page) {
  await expect(page.getByRole("application", { name: "Application" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Add item" })).toBeAttached();
}

// Every test fails if its page logged an error: wasm panics show up here first.
let errors: string[] = [];
test.beforeEach(async ({ page }) => {
  errors = [];
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });
  page.on("pageerror", (error) => errors.push(error.message));
});
test.afterEach(() => {
  expect(errors).toEqual([]);
});

test("an item added through the accessibility tree is still there after a reload", async ({ page }) => {
  await page.goto(APP);
  await ready(page);

  // Screen readers edit the accessible <input> directly; egui picks up its value.
  await page.getByRole("textbox", { name: "New item" }).fill("Kept item");
  // egui enables the button on the frame after it has the text.
  await expect(page.getByRole("button", { name: "Add item" })).toBeEnabled();
  await press(page, "button", "Add item");
  await expect(page.getByRole("checkbox", { name: "Kept item" })).toBeAttached();
  const saved = () =>
    page.evaluate(
      () =>
        new Promise<string>(async (resolve, reject) => {
          // Named after the project.
          const name = (await indexedDB.databases()).find((db) => db.name?.endsWith(".state"))?.name;
          if (!name) return resolve("");
          const open = indexedDB.open(name);
          open.onerror = () => reject(open.error);
          open.onsuccess = () => {
            const get = open.result.transaction("state").objectStore("state").get("primary");
            get.onsuccess = () => resolve(new TextDecoder().decode(get.result));
            get.onerror = () => reject(get.error);
          };
        }),
    );
  await expect.poll(saved).toContain("Kept item");

  await page.reload();
  await ready(page);
  await expect(page.getByRole("checkbox", { name: "Kept item" })).toBeAttached();
});

test("the accessibility tree has no detectable WCAG 2 A/AA violations", async ({ page }) => {
  await page.goto(APP);
  await ready(page);
  // The canvas pixels are not inspectable; axe checks the ARIA tree screen readers read.
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa"])
    // eframe's own hidden text-input helper (IME and mobile keyboards), not part of the app.
    .exclude("input[autocapitalize='off']:not([data-accesskit-id])")
    .analyze();
  expect(results.violations).toEqual([]);
});

test("a display choice is stored where the static pages read it", async ({ page }) => {
  await page.goto(APP);
  await ready(page);
  await press(page, "button", /Display/);
  await page.getByRole("radio", { name: "Light", exact: true }).dispatchEvent("click");
  await expect
    .poll(() =>
      page.evaluate(() => {
        const key = Object.keys(localStorage).find((name) => name.endsWith(".prefs"));
        return key ? localStorage.getItem(key) : null;
      }),
    )
    .toContain("light");
});

test("the static pages are real, accessible pages", async ({ page }) => {
  test.skip(!hasPages, "no static pages");
  for (const path of ["/", "/about", "/help", "/privacy"]) {
    await page.goto(path);
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
    const results = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa"]).analyze();
    expect(results.violations, path).toEqual([]);
  }
});
